//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8f3908ef8a4eef73(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<4>;
	let mut v93: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v188: bool;
	let mut v239: bool;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v289: R<2>;
	let mut v290: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v248: u32;
	let mut v251: u64;
	let mut v252: u32;
	let mut v254: bool;
	let mut v291: bool;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v259: u32;
	let mut v264: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v339: R<2>;
	let mut v340: u32;
	let mut v227: bool;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v300: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v311: u32;
	let mut v313: bool;
	let mut v341: bool;
	let mut v232: R<2>;
	let mut v234: u32;
	let mut v278: u32;
	let mut v316: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v350: u32;
	let mut v354: u32;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v381: bool;
	let mut v286: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v396: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v407: u32;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v336: u32;
	let mut v371: u32;
	let mut v416: bool;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v434: bool;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v569: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v544: u32;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v447: u32;
	let mut v451: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v465: u32;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v471: u32;
	let mut v586: u32;
	let mut v589: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v605: R<2>;
	let mut v606: i64;
	let mut v607: i32;
	let mut v608: i64;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v914: u64;
	let mut v915: u32;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: bool;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v633: bool;
	let mut v647: R<2>;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v956: u64;
	let mut v958: u32;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v541: u32;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v657: bool;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v500: bool;
	let mut v503: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v911: u32;
	let mut v517: u32;
	let mut v521: u32;
	let mut v522: bool;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v665: u32;
	let mut v670: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v679: u32;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v693: u32;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v699: u32;
	let mut v534: bool;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v539: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: bool;
	let mut v721: u64;
	let mut v722: u32;
	let mut v725: R<2>;
	let mut v726: u32;
	let mut v727: R<2>;
	let mut v908: u32;
	let mut v728: bool;
	let mut v756: bool;
	let mut v730: R<2>;
	let mut v760: R<2>;
	let mut v763: R<2>;
	let mut v731: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v745: u64;
	let mut v746: u32;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: u32;
	let mut v751: R<2>;
	let mut v752: u32;
	let mut v754: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v792: R<2>;
	let mut v794: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v768: bool;
	let mut v871: R<2>;
	let mut v872: u32;
	let mut v873: R<2>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v815: bool;
	let mut v776: u32;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v874: bool;
	let mut v820: u32;
	let mut v821: u32;
	let mut v822: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v828: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v876: R<2>;
	let mut v834: bool;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v788: u32;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: bool;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v844: R<2>;
	let mut v850: R<2>;
	let mut v897: u32;
	let mut v900: R<2>;
	let mut v902: R<4>;
	let mut v903: R<2>;
	let mut v851: bool;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v864: R<2>;
	let mut v866: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(61440);
	i9c8e94a77e689ade(cx, fp.wrapping_add(44544), v27, v88.wrapping_sub(v89));
	v92 = fla((fp as u64).wrapping_add(7936), 176);
	v93 = (l64(v92)[first(&v27) & 7] as u64);
	core::ptr::copy((v93 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v95 = ia215259217eebe44(cx, fp.wrapping_add(44544), v27, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = i6506bd37c82c5674(cx, fp.wrapping_add(44544), v27, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v86) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v115 = v114.wrapping_add(360u64);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v27, v136);
			v138 = bic_r(v27, v137);
			v139 = any(&v138);
			if v139 {
				v142 = cne_r(v129, splat(0u32 as u32));
				v143 = and_r(v138, v142);
				v144 = orr_r(v137, v143);
				v145 = bic_r(v138, v144);
				v146 = any(&v145);
				if v146 {
					v149 = (fp as u64).wrapping_add(26880);
					v150 = (fp as u64).wrapping_add(59392);
					i61fbe2ec6660b971(cx, fp.wrapping_add(44544), v145, v88, v106, v149.wrapping_sub(v150));
					v154 = (((v149.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v156 = (((v103.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v157 = if4d177b29973b08b(cx, fp.wrapping_add(44544), v145, v88, v156);
					v158 = i9cc0a3dd6ea48dbb(cx, fp.wrapping_add(44544), v145, v88, v106);
					v160 = (((v157.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v161 = v157.wrapping_add(504u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					(v165, v166) = (v145, 0u32);
					'l12: loop {
						'b17: {
							v167 = any(&v165);
							if v167 {
								v170 = splat(if ((v166 < v158)) { u32::MAX } else { 0 });
								v171 = and_r(v165, v170);
								v172 = any(&v171);
								if v172 {
									'b22: {
										v176 = 2784u32.wrapping_add(16u32.wrapping_mul(v166));
										v179 = (((v157.wrapping_add(((v176 as u64))) as u64)) as *const u32).read_unaligned();
										v183 = (((v157.wrapping_add(((v176.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (((v157.wrapping_add(((v176.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (v187 == 0u32);
										if v188 {
											v192 = bsl_r(v171, splat(if ((v183 > 0u32)) { u32::MAX } else { 0 }), splat(if v188 { u32::MAX } else { 0 }));
											v195 = v192;
											break 'b22;
										} else {
											v195 = splat(if v188 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v196 = v195;
										v197 = and_r(v171, v196);
										v198 = any(&v197);
										if v198 {
											'b39: {
												v204 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v179)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v157.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												v210 = splat(if v209 { u32::MAX } else { 0 });
												v211 = and_r(v197, v210);
												v212 = any(&v211);
												if v212 {
													v227 = ia0b503ca5bd77804(cx, fp.wrapping_add(44544), v211, v157, v204);
													v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v231 = v228;
													break 'b39;
												} else {
													v231 = splat(if v209 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v232 = bsl_r(v197, v231, splat(if false { u32::MAX } else { 0 }));
											v215 = v232;
											break 'b34;
										} else {
											v215 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v218 = v157.wrapping_add(((v176.wrapping_add(8u32) as u64)));
									v219 = v215;
									v220 = bic_r(v171, v219);
									v222 = (words2(bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)))[first(&v171) & 7] as u32);
									(((v218 as u64)) as *mut u32).write_unaligned(v222);
									v224 = bic_r(v171, v144);
									v225 = any(&v224);
									if v225 {
										v234 = v166.wrapping_add(1u32);
										(v165, v166) = (v224, v234);
										continue 'l12;
									} else {
										(v237, v238) = (v145, 0u32);
										break 'b17;
									}
								} else {
									(v237, v238) = (v145, 0u32);
									break 'b17;
								}
							} else {
								(v237, v238) = (v145, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v239 = any(&v237);
								if v239 {
									v242 = splat(if ((v238 < v158)) { u32::MAX } else { 0 });
									v243 = and_r(v237, v242);
									v244 = any(&v243);
									if v244 {
										'b35: {
											v248 = 2784u32.wrapping_add(16u32.wrapping_mul(v238));
											v251 = v157.wrapping_add(((v248.wrapping_add(8u32) as u64)));
											v252 = (((v251 as u64)) as *const u32).read_unaligned();
											v254 = (((v252 & 1u32)) != 0u32);
											if v254 {
												v259 = (((v157.wrapping_add(((v248 as u64))) as u64)) as *const u32).read_unaligned();
												v264 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = (((v157.wrapping_add(((v264.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v269 = iead967f395f65526(cx, fp.wrapping_add(46592), v243, v157, v158, v160, v268, v268);
												v270 = bsl_r(v243, splat(if v269 { u32::MAX } else { 0 }), splat(if v254 { u32::MAX } else { 0 }));
												v273 = v270;
												break 'b35;
											} else {
												v273 = splat(if v254 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v274 = v273;
											v275 = and_r(v243, v274);
											v276 = any(&v275);
											if v276 {
												v278 = (((v251 as u64)) as *const u32).read_unaligned();
												(((v251 as u64)) as *mut u32).write_unaligned(((v278 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v283 = bic_r(v243, v144);
										v284 = any(&v283);
										if v284 {
											v286 = v238.wrapping_add(1u32);
											(v237, v238) = (v283, v286);
											continue 'l17;
										} else {
											(v289, v290) = (v145, 0u32);
											break 'b25;
										}
									} else {
										(v289, v290) = (v145, 0u32);
										break 'b25;
									}
								} else {
									(v289, v290) = (v145, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v291 = any(&v289);
									if v291 {
										v294 = splat(if ((v290 < v158)) { u32::MAX } else { 0 });
										v295 = and_r(v289, v294);
										v296 = any(&v295);
										if v296 {
											'b49: {
												v300 = 2784u32.wrapping_add(16u32.wrapping_mul(v290));
												v304 = (((v157.wrapping_add(((v300.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v305 = (v304 == 0u32);
												v306 = splat(if v305 { u32::MAX } else { 0 });
												v307 = and_r(v295, v306);
												v311 = (((base_on(&v307, (v157.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v313 = (v305 & ((v311 > 0u32)));
												if v313 {
													v316 = i139f53d07ee1c1c1(cx, fp.wrapping_add(44544), v295, v157, v158, v160, v290);
													v317 = bsl_r(v295, splat(if v316 { u32::MAX } else { 0 }), splat(if v313 { u32::MAX } else { 0 }));
													v320 = v317;
													break 'b49;
												} else {
													v320 = splat(if v313 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v321 = v320;
												v322 = and_r(v295, v321);
												v323 = any(&v322);
												if v323 {
													v327 = v157.wrapping_add(((v300.wrapping_add(8u32) as u64)));
													v328 = (((v327 as u64)) as *const u32).read_unaligned();
													(((v327 as u64)) as *mut u32).write_unaligned(((v328 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v333 = bic_r(v295, v144);
											v334 = any(&v333);
											if v334 {
												v336 = v290.wrapping_add(1u32);
												(v289, v290) = (v333, v336);
												continue 'l25;
											} else {
												(v339, v340) = (v145, 0u32);
												break 'b38;
											}
										} else {
											(v339, v340) = (v145, 0u32);
											break 'b38;
										}
									} else {
										(v339, v340) = (v145, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v341 = any(&v339);
										if v341 {
											v344 = splat(if ((v340 < v158)) { u32::MAX } else { 0 });
											v345 = and_r(v339, v344);
											v346 = any(&v345);
											if v346 {
												'b62: {
													v350 = 2784u32.wrapping_add(16u32.wrapping_mul(v340));
													v354 = (((v157.wrapping_add(((v350.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v357 = splat(if ((((v354 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v358 = and_r(v345, v357);
													v359 = any(&v358);
													if v359 {
														(((v157.wrapping_add(((v350.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v368 = bic_r(v345, v144);
												v369 = any(&v368);
												if v369 {
													v371 = v340.wrapping_add(1u32);
													(v339, v340) = (v368, v371);
													continue 'l38;
												} else {
													(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v381 = any(&v374);
											if v381 {
												v390 = splat(if ((v375 < v158)) { u32::MAX } else { 0 });
												v391 = and_r(v374, v390);
												v392 = any(&v391);
												if v392 {
													'b75: {
														v396 = 2784u32.wrapping_add(16u32.wrapping_mul(v375));
														v399 = (((v157.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
														v403 = (((v157.wrapping_add(((v396.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v407 = (((v157.wrapping_add(((v396.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v409 = splat(if ((v407 != 0u32)) { u32::MAX } else { 0 });
														v410 = and_r(v391, v409);
														v411 = bic_r(v391, v410);
														v412 = bic_r(v411, v144);
														v413 = any(&v412);
														if v413 {
															v416 = i452a6225912f6590(cx, fp.wrapping_add(44544), v412, v157, v158, v160, v375);
															(v427, v428, v429, v430, v431, v432, v433) = (v412, 0u32, v376, v377, v378, v379, v380);
															'l74: loop {
																v434 = any(&v427);
																if v434 {
																	v437 = splat(if ((v428 < v403)) { u32::MAX } else { 0 });
																	v438 = and_r(v427, v437);
																	v439 = any(&v438);
																	if v439 {
																		'b100: {
																			'b96: {
																				v447 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v399.wrapping_add(v428))) as u64))) as u64)) as *const u32).read_unaligned();
																				v451 = (((v157.wrapping_add(((v447.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v453 = splat(if ((v451 == 0u32)) { u32::MAX } else { 0 });
																				v454 = and_r(v438, v453);
																				v455 = bic_r(v438, v454);
																				v457 = splat(if ((v451 == 2u32)) { u32::MAX } else { 0 });
																				v458 = and_r(v455, v457);
																				v459 = bsl_r(v458, splat(3u32 as u32), splat(0u32 as u32));
																				v460 = orr_r(v454, v458);
																				v461 = bic_r(v455, v460);
																				v465 = (((base_on(&v461, (v157.wrapping_add(((v447.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v467 = splat(if ((v465 == 4294967295u32)) { u32::MAX } else { 0 });
																				v468 = bic_r(v461, v467);
																				v471 = (words2(bsl_r(v461, bsl_r(v468, splat(2u32 as u32), splat(1u32 as u32)), v459))[first(&v438) & 7] as u32);
																				if v416 {
																					if ((v471 == 3u32)) {
																						(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v439 {
																				'b114: {
																					if ((v471 == 0u32)) {
																						v492 = bsl_r(v438, add_r(v429, splat(1u32 as u32)), v429);
																						(v496, v497, v498, v499) = (v492, v430, v431, v432);
																						break 'b114;
																					} else {
																						if ((v471 == 1u32)) {
																							v503 = bsl_r(v438, add_r(v430, splat(1u32 as u32)), v430);
																							(v496, v497, v498, v499) = (v429, v503, v431, v432);
																							break 'b114;
																						} else {
																							if ((v471 == 2u32)) {
																								v508 = bsl_r(v438, add_r(v431, splat(1u32 as u32)), v431);
																								(v496, v497, v498, v499) = (v429, v430, v508, v432);
																								break 'b114;
																							} else {
																								v511 = bsl_r(v438, add_r(v432, splat(1u32 as u32)), v432);
																								(v496, v497, v498, v499) = (v429, v430, v431, v511);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v500 = (v471 == 2u32);
																					if v500 {
																						'b132: {
																							v517 = (((v157.wrapping_add(((v447.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (((v157.wrapping_add(((v447.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v522 = (v517 == v521);
																							v523 = splat(if v522 { u32::MAX } else { 0 });
																							v524 = bic_r(v438, v523);
																							v525 = any(&v524);
																							if v525 {
																								v534 = iead967f395f65526(cx, fp.wrapping_add(46592), v524, v157, v158, v160, v517, v521);
																								v535 = bsl_r(v524, splat(if v534 { u32::MAX } else { 0 }), splat(if v522 { u32::MAX } else { 0 }));
																								v538 = v535;
																								break 'b132;
																							} else {
																								v538 = splat(if v522 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v539 = bsl_r(v438, v538, splat(if v500 { u32::MAX } else { 0 }));
																						v528 = v539;
																						break 'b129;
																					} else {
																						v528 = splat(if v500 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v529 = v528;
																				v530 = and_r(v438, v529);
																				v532 = bsl_r(v530, add_r(v433, splat(1u32 as u32)), v433);
																				(v480, v481, v482, v483, v484) = (v496, v497, v498, v499, v532);
																				break 'b100;
																			} else {
																				(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																				break 'b100;
																			}
																		}
																		v485 = bic_r(v438, v144);
																		v486 = any(&v485);
																		if v486 {
																			v541 = v428.wrapping_add(1u32);
																			(v427, v428, v429, v430, v431, v432, v433) = (v485, v541, v480, v481, v482, v483, v484);
																			continue 'l74;
																		} else {
																			(v419, v420, v421, v422, v423) = (v480, v481, v482, v483, v484);
																			break 'b75;
																		}
																	} else {
																		(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																		break 'b75;
																	}
																} else {
																	(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																	break 'b75;
																}
															}
														} else {
															(v419, v420, v421, v422, v423) = (v376, v377, v378, v379, v380);
															break 'b75;
														}
													}
													v424 = bic_r(v391, v144);
													v425 = any(&v424);
													if v425 {
														v544 = v375.wrapping_add(1u32);
														(v374, v375, v376, v377, v378, v379, v380) = (v424, v544, v419, v420, v421, v422, v423);
														continue 'l52;
													} else {
														(v383, v384, v385, v386, v387) = (v419, v420, v421, v423, v422);
														break 'b65;
													}
												} else {
													(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
													break 'b65;
												}
											} else {
												(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
												break 'b65;
											}
										}
										if v146 {
											v548 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v383));
											v550 = add_r(v548, mul_r(splat(4u32 as u32), v384));
											v552 = add_r(v550, mul_r(splat(4u32 as u32), v385));
											(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v386, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v569 = any(&v555);
													if v569 {
														v580 = splat(if ((v556 < v158)) { u32::MAX } else { 0 });
														v581 = and_r(v555, v580);
														v582 = any(&v581);
														if v582 {
															'b97: {
																v586 = 2784u32.wrapping_add(16u32.wrapping_mul(v556));
																v589 = (((v157.wrapping_add(((v586 as u64))) as u64)) as *const u32).read_unaligned();
																v593 = (((v157.wrapping_add(((v586.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v597 = (((v157.wrapping_add(((v586.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v599 = splat(if ((v597 != 0u32)) { u32::MAX } else { 0 });
																v600 = and_r(v581, v599);
																v601 = any(&v600);
																if v601 {
																	v605 = bsl_r(v600, add_r(v557, splat(1u32 as u32)), v557);
																	v606 = i81b819aa0173df42(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 0u32);
																	v607 = (v606 as i32);
																	v608 = i81b819aa0173df42(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 1u32);
																	v609 = (v608 as u32);
																	v610 = ceq_r(v558, splat(0u32 as u32));
																	v612 = orr_r(v610, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v607 as u32).0[r]), vreinterpretq_s32_u32(v559.0[r])))));
																	v613 = ceq_r(splat(v607 as u32), v559);
																	v617 = orr_r(v612, and_r(v613, clt_r(splat(v609 as u32), v560)));
																	v618 = and_r(v600, v617);
																	v619 = bsl_r(v618, splat(v607 as u32), v559);
																	v620 = bsl_r(v618, splat(v609 as u32), v560);
																	v621 = bsl_r(v618, splat(v597 as u32), v558);
																	(v624, v625, v626, v627, v628) = (v600, v605, v621, v619, v620);
																	break 'b97;
																} else {
																	(v624, v625, v626, v627, v628) = (v58, v557, v558, v559, v560);
																	break 'b97;
																}
															}
															'b111: {
																v629 = bic_r(v581, v624);
																v630 = bic_r(v629, v144);
																v631 = any(&v630);
																if v631 {
																	v633 = i452a6225912f6590(cx, fp.wrapping_add(44544), v630, v157, v158, v160, v556);
																	(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v630, 0u32, v561, v562, v563, v564, v565, v566, v567, v568);
																	'l110: loop {
																		v657 = any(&v647);
																		if v657 {
																			v660 = splat(if ((v648 < v593)) { u32::MAX } else { 0 });
																			v661 = and_r(v647, v660);
																			v662 = any(&v661);
																			if v662 {
																				'b136: {
																					'b135: {
																						v665 = v589.wrapping_add(v648);
																						v670 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v665)) as u64))) as u64)) as *const u32).read_unaligned();
																						v674 = (((v157.wrapping_add(((v670.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v675 = v670.wrapping_add(48u32);
																						v679 = (((v157.wrapping_add(((v670.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v681 = splat(if ((v679 == 0u32)) { u32::MAX } else { 0 });
																						v682 = and_r(v661, v681);
																						v683 = bic_r(v661, v682);
																						v685 = splat(if ((v679 == 2u32)) { u32::MAX } else { 0 });
																						v686 = and_r(v683, v685);
																						v687 = bsl_r(v686, splat(3u32 as u32), splat(0u32 as u32));
																						v688 = orr_r(v682, v686);
																						v689 = bic_r(v683, v688);
																						v693 = (((base_on(&v689, (v157.wrapping_add(((v670.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v695 = splat(if ((v693 == 4294967295u32)) { u32::MAX } else { 0 });
																						v696 = bic_r(v689, v695);
																						v699 = (words2(bsl_r(v689, bsl_r(v696, splat(2u32 as u32), splat(1u32 as u32)), v687))[first(&v661) & 7] as u32);
																						if v633 {
																							if ((v699 == 3u32)) {
																								(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v662 {
																						v721 = v157.wrapping_add(((v670.wrapping_add(8u32) as u64)));
																						v722 = (((v721 as u64)) as *const u32).read_unaligned();
																						(v725, v726, v727) = (v661, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v728 = any(&v725);
																								if v728 {
																									'b147: {
																										v756 = (v726 < 8u32);
																										if v756 {
																											v760 = bsl_r(v725, ceq_r(v727, splat(4294967295u32 as u32)), splat(if v756 { u32::MAX } else { 0 }));
																											v763 = v760;
																											break 'b147;
																										} else {
																											v763 = splat(if v756 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v764 = v763;
																									v765 = and_r(v725, v764);
																									v766 = any(&v765);
																									if v766 {
																										'b160: {
																											v768 = (v722 != 0u32);
																											if v768 {
																												v776 = (((v157.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v726))) as u64))) as u64)) as *const u32).read_unaligned();
																												v778 = bsl_r(v765, splat(if ((v776 == v722)) { u32::MAX } else { 0 }), splat(if v768 { u32::MAX } else { 0 }));
																												v781 = v778;
																												break 'b160;
																											} else {
																												v781 = splat(if v768 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v782 = v781;
																										v783 = and_r(v765, v782);
																										v784 = bsl_r(v783, splat(v726 as u32), v727);
																										v785 = bic_r(v765, v144);
																										v786 = any(&v785);
																										if v786 {
																											v788 = v726.wrapping_add(1u32);
																											(v725, v726, v727) = (v785, v788, v784);
																											continue 'l141;
																										} else {
																											v730 = v784;
																											break 'b146;
																										}
																									} else {
																										v730 = v727;
																										break 'b146;
																									}
																								} else {
																									v730 = v727;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v731 = bic_r(v661, v144);
																								if any(&v731) { (((v157.wrapping_add(((v670.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v730)[last(&v731)] as u32)); }
																								v736 = ceq_r(v730, splat(4294967295u32 as u32));
																								v737 = (v699 == 0u32);
																								v739 = and_r(v736, splat(if v737 { u32::MAX } else { 0 }));
																								v740 = and_r(v731, v739);
																								v742 = bsl_r(v740, add_r(v649, splat(1u32 as u32)), v649);
																								v745 = v157.wrapping_add(((v670.wrapping_add(28u32) as u64)));
																								v746 = (((base_on(&v731, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v748 = cgt_r(splat(v746 as u32), v650);
																								v749 = and_r(v731, v748);
																								v750 = (((base_on(&v749, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v751 = bsl_r(v749, splat(v750 as u32), v650);
																								v752 = i970536bf45044709(cx, fp.wrapping_add(44544), v731, v157, v670);
																								v754 = bsl_r(v731, add_r(v651, splat(v752 as u32)), v651);
																								if v737 {
																									v792 = bsl_r(v731, add_r(v652, splat(1u32 as u32)), v652);
																									v794 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v652));
																									{ let i = words2(v794); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v801, v802, v803, v804, v805) = (v792, v653, v654, v655, v656);
																									break 'b152;
																								} else {
																									if ((v699 == 1u32)) {
																										v808 = bsl_r(v731, add_r(v653, splat(1u32 as u32)), v653);
																										v810 = add_r(v548, mul_r(splat(4u32 as u32), v653));
																										{ let i = words2(v810); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v801, v802, v803, v804, v805) = (v652, v808, v654, v655, v656);
																										break 'b152;
																									} else {
																										'b165: {
																											v815 = (v699 == 2u32);
																											if v815 {
																												'b171: {
																													v820 = (((base_on(&v731, (v157.wrapping_add(((v675.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v821 = (((base_on(&v731, (v721 as u64)) as u64)) as *const u32).read_unaligned();
																													v822 = (v820 == v821);
																													v823 = splat(if v822 { u32::MAX } else { 0 });
																													v824 = bic_r(v731, v823);
																													v825 = any(&v824);
																													if v825 {
																														v834 = iead967f395f65526(cx, fp.wrapping_add(46592), v824, v157, v158, v160, v820, v821);
																														v835 = bsl_r(v824, splat(if v834 { u32::MAX } else { 0 }), splat(if v822 { u32::MAX } else { 0 }));
																														v838 = v835;
																														break 'b171;
																													} else {
																														v838 = splat(if v822 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v839 = bsl_r(v731, v838, splat(if v815 { u32::MAX } else { 0 }));
																												v828 = v839;
																												break 'b165;
																											} else {
																												v828 = splat(if v815 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v829 = v828;
																											v830 = and_r(v731, v829);
																											v831 = bic_r(v731, v829);
																											v832 = any(&v830);
																											if v832 {
																												v842 = bsl_r(v830, add_r(v654, splat(1u32 as u32)), v654);
																												v844 = add_r(v550, mul_r(splat(4u32 as u32), v654));
																												{ let i = words2(v844); stj_u32(v830, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v850 = v842;
																												break 'b178;
																											} else {
																												v850 = v654;
																												break 'b178;
																											}
																										}
																										v851 = any(&v831);
																										if v851 {
																											if v815 {
																												v856 = bsl_r(v831, add_r(v655, splat(1u32 as u32)), v655);
																												v858 = add_r(v550, mul_r(splat(4u32 as u32), v655));
																												{ let i = words2(v858); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v856, v656);
																												break 'b152;
																											} else {
																												v864 = bsl_r(v831, add_r(v656, splat(1u32 as u32)), v656);
																												v866 = add_r(v552, mul_r(splat(4u32 as u32), v656));
																												{ let i = words2(v866); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v864);
																												break 'b152;
																											}
																										} else {
																											(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v656);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v871, v872, v873) = (v731, 0u32, splat(v675 as u32));
																							'l157: loop {
																								'b170: {
																									v874 = any(&v871);
																									if v874 {
																										v879 = splat(if ((v872 < v674)) { u32::MAX } else { 0 });
																										v880 = and_r(v871, v879);
																										v881 = any(&v880);
																										if v881 {
																											v884 = add_r(v873, splat(8u32 as u32));
																											v887 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v880, v884), 1);
																											v892 = bsl_r(v880, add_r(v873, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v887)))), v873);
																											v893 = bic_r(v880, v144);
																											v894 = any(&v893);
																											if v894 {
																												v897 = v872.wrapping_add(1u32);
																												(v871, v872, v873) = (v893, v897, v892);
																												continue 'l157;
																											} else {
																												v876 = v892;
																												break 'b170;
																											}
																										} else {
																											v876 = v873;
																											break 'b170;
																										}
																									} else {
																										v876 = v873;
																										break 'b170;
																									}
																								}
																								if v633 {
																									v900 = add_r(v876, splat(12u32 as u32));
																									v902 = add64(splat64(v157 as u64), cat_w(v900, R([vdupq_n_u32(0); 2])));
																									v903 = ld_u32(base_on(&v731, 0u64.wrapping_add((v157 as u64))), ix_on(v731, v900), 1);
																									{ let i = words2(v900); stj_u32(v731, orr_r(v903, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								} else {
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																						break 'b136;
																					}
																				}
																				v716 = bic_r(v661, v144);
																				v717 = any(&v716);
																				if v717 {
																					v908 = v648.wrapping_add(1u32);
																					(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v716, v908, v708, v709, v710, v711, v712, v713, v714, v715);
																					continue 'l110;
																				} else {
																					(v636, v637, v638, v639, v640, v641, v642, v643) = (v708, v709, v710, v711, v712, v713, v714, v715);
																					break 'b111;
																				}
																			} else {
																				(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																				break 'b111;
																			}
																		} else {
																			(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																			break 'b111;
																		}
																	}
																} else {
																	(v636, v637, v638, v639, v640, v641, v642, v643) = (v561, v562, v563, v564, v565, v566, v567, v568);
																	break 'b111;
																}
															}
															v644 = bic_r(v581, v144);
															v645 = any(&v644);
															if v645 {
																v911 = v556.wrapping_add(1u32);
																(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v644, v911, v625, v626, v627, v628, v636, v637, v638, v639, v640, v641, v642, v643);
																continue 'l76;
															} else {
																(v571, v572, v573, v574, v575, v576, v577) = (v625, v637, v636, v638, v626, v627, v628);
																break 'b87;
															}
														} else {
															(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
															break 'b87;
														}
													} else {
														(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
														break 'b87;
													}
												}
												if v146 {
													'b105: {
														v914 = v157.wrapping_add(476u64);
														v915 = i39fc7e589ebd9b88(cx, fp.wrapping_add(44544), v145, v157, v158);
														(((v914 as u64)) as *mut u32).write_unaligned(v915);
														(((v157.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v571)[last(&v145)] as u32));
														(((v157.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v145)] as u32));
														(((v157.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v383)[last(&v145)] as u32));
														(((v161 as u64)) as *mut u32).write_unaligned(v162);
														(((v157.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v384)[last(&v145)] as u32));
														(((v157.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v548)[last(&v145)] as u32));
														(((v157.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v385)[last(&v145)] as u32));
														(((v157.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v550)[last(&v145)] as u32));
														(((v157.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v145)] as u32));
														(((v157.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v552)[last(&v145)] as u32));
														(((v157.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v573)[last(&v145)] as u32));
														(((v157.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v145)] as u32));
														(((v157.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v574)[last(&v145)] as u32));
														v943 = cne_r(v575, splat(0u32 as u32));
														v944 = and_r(v145, v943);
														v945 = any(&v944);
														if v945 {
															(((v157.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v575)[last(&v944)] as u32));
															(((v157.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v576)[last(&v944)] as i32));
															(((v157.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v577)[last(&v944)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v956 = v114.wrapping_add(412u64);
													v958 = (((v157.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v956 as u64)) as *mut u32).write_unaligned(v958.wrapping_sub(320u32));
													v962 = cne_r(v571, splat(0u32 as u32));
													v963 = and_r(v145, v962);
													v964 = any(&v963);
													if v964 {
														(((v115 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v575))[last(&v963)] as u32));
														return ;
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
								}
							}
						}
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

/// `sk_remove_rows`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8f870ea9d7432898(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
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
			v16 = i7effba9ace8a84b9(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = iaefd592558674adb(cx, fp.wrapping_add(8192), v1, a1, splat(a2 as u32), (lo::<2, 4>(v16)), splat(a5 as u32));
			i320bb5138d23cd73(cx, fp.wrapping_add(8192), v1, a0, v19, 1u64);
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

/// `ch_single`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8f956bdc4b9c6bc5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v36: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v118: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v18 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v19 = i29bc629390c14d5e(cx, fp.wrapping_add(10752), v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v3, v19, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v21);
			if v31 {
				v40 = cne_r(v22, splat(4294967295u32 as u32));
				v41 = and_r(v21, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = id8e586b7e60553dd(cx, fp.wrapping_add(18432), v41, a0, splat(v18 as u32), v22, splat(2u32 as u32));
						v46 = bsl_w(v41, v45, v23);
						v47 = id8e586b7e60553dd(cx, fp.wrapping_add(18432), v41, a0, splat(v18 as u32), v22, splat(3u32 as u32));
						v48 = bsl_w(v41, v47, v24);
						v49 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v25);
						v50 = id8e586b7e60553dd(cx, fp.wrapping_add(10752), v41, a0, splat(v18 as u32), v22, splat(4u32 as u32));
						v51 = id200bbf21e97bf08(cx, fp.wrapping_add(10752), v41, a1, v50);
						v52 = v51;
						v53 = and_r(v41, v52);
						v54 = bic_r(v41, v53);
						v55 = bic_r(v54, v26);
						v56 = any(&v55);
						if v56 {
							v59 = id8e586b7e60553dd(cx, fp.wrapping_add(10752), v55, a0, splat(v18 as u32), v22, splat(5u32 as u32));
							v60 = ib2577952e43a4b4c(cx, fp.wrapping_add(10752), v55, a0, a2, a3, v46, v48);
							v61 = i5b99a8197d686f2a(cx, fp.wrapping_add(10752), v55, a1, v59, v60);
							v63 = ceq_r(v61, splat(4294967295u32 as u32));
							v64 = and_r(v55, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v27);
							v66 = orr_r(v26, v64);
							v67 = bic_r(v55, v53);
							v68 = bic_r(v67, v66);
							v69 = any(&v68);
							if v69 {
								v80 = i86647e7de8aef221(cx, fp.wrapping_add(10752), v68, a0, a2, a3, v46, v48, (0i64 as i64));
								v82 = ceq_r(v80, splat(4294967295u32 as u32));
								v83 = and_r(v68, v82);
								v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v65);
								v85 = orr_r(v66, v83);
								v86 = bic_r(v68, v53);
								v87 = bic_r(v86, v85);
								v88 = any(&v87);
								if v88 {
									v91 = cat_w(v80, R([vdupq_n_u32(0); 2]));
									v92 = fla((fp as u64).wrapping_add(9728), 8);
									v93 = i4bef4c48352c3a2d(cx, fp.wrapping_add(10752), v87, splat64(a0 as u64), a2, v91, v92);
									v95 = cne_r(v93, splat(1u32 as u32));
									v96 = and_r(v87, v95);
									v97 = bsl_r(v96, splat(if false { u32::MAX } else { 0 }), v84);
									v98 = orr_r(v85, v96);
									v99 = bic_r(v87, v53);
									v100 = bic_r(v99, v98);
									v101 = v28;
									v102 = and_r(v100, v101);
									v103 = ld64n((fp as u64).wrapping_add(9728) as u64);
									v106 = and_r(v28, ne64(v29, v103));
									v107 = and_r(v100, v106);
									v108 = bsl_r(v107, splat(if false { u32::MAX } else { 0 }), v97);
									v109 = orr_r(v98, v107);
									v110 = bic_r(v100, v53);
									v111 = bic_r(v110, v109);
									v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v30);
									v113 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v28);
									v114 = ld64n((fp as u64).wrapping_add(9728) as u64);
									v115 = bsl_w(v111, v114, v29);
									(v72, v73, v74, v75, v76) = (v109, v108, v113, v115, v112);
									break 'b11;
								} else {
									(v72, v73, v74, v75, v76) = (v85, v84, v28, v29, v30);
									break 'b11;
								}
							} else {
								(v72, v73, v74, v75, v76) = (v66, v65, v28, v29, v30);
								break 'b11;
							}
						} else {
							(v72, v73, v74, v75, v76) = (v26, v27, v28, v29, v30);
							break 'b11;
						}
					}
					v77 = bic_r(v41, v72);
					v78 = any(&v77);
					if v78 {
						v118 = i28f18aceedadedcb(cx, fp.wrapping_add(10752), v77, a0, a2, a3, v49, v46, v48);
						(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v77, v118, v46, v48, v49, v72, v73, v74, v75, v76);
						continue 'l1;
					} else {
						(v33, v34, v35) = (v72, v76, v73);
						break 'b6;
					}
				} else {
					(v33, v34, v35) = (v26, v30, v27);
					break 'b6;
				}
			} else {
				(v33, v34, v35) = (v26, v30, v27);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v33);
		return bsl_r(v36, v34, v35);
	}
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8ff0e6b8e334c4b4(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v5, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla((fp as u64).wrapping_add(19968), 216);
				v105 = (fp as u64).wrapping_add(19968);
				v106 = (fp as u64).wrapping_add(58880);
				i75b747f85bc203b3(cx, fp.wrapping_add(38912), v101, v51, v66, v69, false, v105.wrapping_sub(v106));
				v110 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v66.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v101, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				v115 = (fp as u64).wrapping_add(35840);
				v116 = (fp as u64).wrapping_add(41984);
				i28795cd609fa7567(cx, fp.wrapping_add(38912), v101, v113, v110, v115.wrapping_sub(v116));
				v120 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v122 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v124 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v125 = (((v111 as u64)) as *const u32).read_unaligned();
				v126 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v101, v51, v125);
				v127 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v101) as u64 * 64)) as *const u32).read_unaligned();
				ieb697d0684ac9577(cx, fp.wrapping_add(38912), v101, v104, v120, 12u32, v120, v127, v124, v110, v92);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i903574872e4f1638(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i2c1c50208773bc8e(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i903a88d204c4038d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `k0_relation`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i903d5a153251f1b0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i5729e87b1d28e8b7(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i71022c63cae7c2f9(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9084996808f1d99a(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v8: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v181: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v233: u32;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v240: R<4>;
	let mut v242: u64;
	let mut v279: u32;
	let mut v281: R<4>;
	let mut v286: R<4>;
	let mut v287: i32;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v267: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v316: R<4>;
	let mut v317: u64;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: u32;
	let mut v340: u64;
	let mut v341: u64;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	v8 = k;
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(49152);
	i9c8e94a77e689ade(cx, fp.wrapping_add(32256), v8, v59.wrapping_sub(v60));
	v63 = fla((fp as u64).wrapping_add(7936), 176);
	v64 = (l64(v63)[first(&v8) & 7] as u64);
	core::ptr::copy((v64 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v66 = ifdfb7ef6cf0b2619(cx, fp.wrapping_add(32256), v8, a3, a27);
	v68 = ceq_r(v66, splat(4294967295u32 as u32));
	v69 = and_r(v8, v68);
	v70 = bic_r(v8, v69);
	v71 = any(&v70);
	if v71 {
		v73 = (words2(v66)[first(&v70) & 7] as u32);
		v74 = ic93f8619d93b61f5(cx, fp.wrapping_add(32256), v70, a3, v73);
		v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v70);
		v77 = mul_r(v66, v76);
		v80 = add64(splat64(a1 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v82 = lda_u32(add64(a3, splat64(16u64 as u64)), v70);
		v83 = mul_r(v66, v82);
		v85 = add64(splat64(a2 as u64), cat_w(v83, R([vdupq_n_u32(0); 2])));
		v89 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v91 = mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v92 = add64(splat64(a4 as u64), v91);
		v93 = add64(splat64(a5 as u64), v91);
		v95 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v89.0[r], v70.0[r])));
		v96 = cne_r(v95, splat(0u32 as u32));
		v97 = v96;
		v98 = bic_r(v70, v97);
		v100 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v89.0[r], v98.0[r])));
		v103 = orr_r(v96, cne_r(v100, splat(0u32 as u32)));
		v104 = and_r(v70, v103);
		v105 = orr_r(v69, v104);
		v106 = bic_r(v70, v105);
		v107 = any(&v106);
		if v107 {
			v112 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(8u32 as u32)), a28);
			v113 = lda_u32(a3, v106);
			v118 = lda_u32_o(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v106);
			v120 = cge_r(v112, v118);
			v121 = and_r(v106, v120);
			v122 = orr_r(v105, v121);
			v123 = bic_r(v106, v122);
			v124 = any(&v123);
			if v124 {
				v128 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v77.0[r], v123.0[r])));
				v129 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v123, v59, v128);
				v131 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v77.0[r], v123.0[r])));
				v132 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v123, v59, v131);
				v134 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v123, v83), 1);
				v136 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v123, v83), 1);
				v137 = (words2(v134)[first(&v123) & 7] as u32);
				v138 = (words2(v136)[first(&v123) & 7] as u32);
				v139 = ic0b420153bbe3aae(cx, fp.wrapping_add(32256), v123, v129, v132, v112, v137, v138);
				v140 = mul_r(splat(8u32 as u32), v112);
				v146 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v123);
				v147 = ceq_r(v139, splat(4294967295u32 as u32));
				v150 = orr_r(v147, ceq_r(v146, splat(268435455u32 as u32)));
				v151 = and_r(v123, v150);
				v152 = orr_r(v122, v151);
				v153 = bic_r(v123, v152);
				v154 = any(&v153);
				if v154 {
					v161 = add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
					v162 = lda_u32(v161, v153);
					v168 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
					v169 = mul_r(splat(8u32 as u32), v168);
					v175 = lda_u32_o(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
					v181 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
					v187 = lda_u32_o(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
					v188 = cne_r(v162, splat(6u32 as u32));
					v189 = ceq_r(v162, splat(6u32 as u32));
					v190 = ceq_r(v162, splat(7u32 as u32));
					v191 = orr_r(v189, v190);
					v192 = v190;
					v193 = and_r(v153, v192);
					v194 = bic_r(v153, v192);
					v200 = lda_u32_o(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v193);
					v201 = bsl_r(v194, v146, v200);
					v203 = ceq_r(v201, splat(268435455u32 as u32));
					v204 = and_r(v153, v203);
					v205 = orr_r(v152, v204);
					v206 = bic_r(v153, v205);
					v207 = any(&v206);
					if v207 {
						v214 = lda_u32_o(add64(v80, mul64(cat_w(add_r(splat(2u32 as u32), v139), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v206);
						v215 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v206, v59, v214);
						(v218, v219) = (v206, 0u32);
						'l11: loop {
							'b16: {
								v220 = any(&v218);
								if v220 {
									v227 = clt_r(splat(v219 as u32), v187);
									v228 = and_r(v218, v227);
									v229 = any(&v228);
									if v229 {
										'b21: {
											v232 = i8b1a4832a728ee42(cx, fp.wrapping_add(32256), v228, v59, v175, v181, v219);
											v233 = v219.wrapping_add(1u32);
											v235 = clt_r(splat(v233 as u32), v187);
											v236 = and_r(v228, v235);
											v237 = any(&v236);
											if v237 {
												v240 = fla((fp as u64).wrapping_add(23808), 128);
												v242 = ((v219 as u64)).wrapping_mul(8u64);
												stj_u64(v236, v232, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v242 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b21;
											} else {
												break 'b21;
											}
										}
										'b27: {
											v247 = v188;
											v248 = and_r(v228, v247);
											v249 = any(&v248);
											if v249 {
												ia79a9d610da05e71(cx, fp.wrapping_add(32256), v248, v215, v146, splat(v219 as u32), v232);
												break 'b27;
											} else {
												break 'b27;
											}
										}
										'b33: {
											v254 = v191;
											v255 = and_r(v228, v254);
											v256 = any(&v255);
											if v256 {
												v259 = ceq_r(splat(v233 as u32), v187);
												v260 = and_r(v255, v259);
												v261 = bic_r(v255, v259);
												v267 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v260);
												ia79a9d610da05e71(cx, fp.wrapping_add(32256), v255, v215, v201, splat(v219 as u32), bsl_w(v261, v232, cat_w(sub_r(splat(4294967295u32 as u32), v267), R([vdupq_n_u32(0); 2]))));
												break 'b33;
											} else {
												break 'b33;
											}
										}
										v274 = bic_r(v228, v205);
										v275 = any(&v274);
										if v275 {
											(v218, v219) = (v274, v233);
											continue 'l11;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							}
							'b22: {
								v222 = v188;
								v223 = and_r(v206, v222);
								v224 = any(&v223);
								if v224 {
									v279 = ((-1i64 as i32) as u32);
									v281 = lda_u64(add64(v215, splat64(600u64 as u64)), v223);
									v286 = add64(v215, add64(v281, cat_w(mul_r(splat(4u32 as u32), v146), R([vdupq_n_u32(0); 2]))));
									v287 = (v279 as i32);
									sta_u32_o(v286, v223, splat(v287 as u32));
									i232a440dfe0fdfd0(cx, fp.wrapping_add(33792), v223, v215, v146, splat(v287 as u32));
									break 'b22;
								} else {
									break 'b22;
								}
							}
							'b28: {
								v292 = v191;
								v293 = and_r(v206, v292);
								v294 = any(&v293);
								if v294 {
									v297 = lda_u64(add64(v215, splat64(600u64 as u64)), v293);
									sta_u32_o(add64(v215, add64(v297, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 2])))), v293, splat((1i64 as i32) as u32));
									i232a440dfe0fdfd0(cx, fp.wrapping_add(33792), v293, v215, v201, splat((1i64 as i32) as u32));
									break 'b28;
								} else {
									break 'b28;
								}
							}
							v308 = cne_r(v136, splat(4u32 as u32));
							v309 = and_r(v206, v308);
							v310 = orr_r(v205, v309);
							v311 = bic_r(v206, v310);
							v312 = any(&v311);
							if v312 {
								'b38: {
									v314 = add64(v80, splat64(40u64 as u64));
									v315 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v77.0[r], v311.0[r])));
									v316 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v311, v59, v315);
									v317 = (l64(v132)[first(&v311) & 7] as u64);
									v319 = eq64(v132, splat64(v317 as u64));
									v320 = bic_r(v311, v319);
									v321 = (l64(v316)[first(&v311) & 7] as u64);
									v323 = eq64(v316, splat64(v321 as u64));
									v324 = bic_r(v311, v323);
									v325 = orr_r(v320, v324);
									v326 = any(&v325);
									if v326 {
										v329 = (l64(v80)[first(&v311) & 7] as u64);
										v330 = (words2(v134)[first(&v311) & 7] as u32);
										v331 = (words2(v136)[first(&v311) & 7] as u32);
										v332 = (fp as u64).wrapping_add(27904);
										v333 = (fp as u64).wrapping_add(35840);
										i41bf0eb8fe6d0836(cx, fp.wrapping_add(32256), v311, v329, v132, v316, 2u32, v330, v331, splat64(0u64 as u64), v332.wrapping_sub(v333));
										break 'b38;
									} else {
										v337 = (l64(v80)[first(&v311) & 7] as u64);
										v338 = (words2(v134)[first(&v311) & 7] as u32);
										v339 = (words2(v136)[first(&v311) & 7] as u32);
										v340 = (fp as u64).wrapping_add(27904);
										v341 = (fp as u64).wrapping_add(35840);
										i1c573199502ecbeb(cx, fp.wrapping_add(32256), v311, v337, v317, v321, 2u32, v338, v339, 0u64, v340.wrapping_sub(v341));
										break 'b38;
									}
								}
								v345 = fla((fp as u64).wrapping_add(27904), 56);
								v346 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v77.0[r], v311.0[r])));
								v347 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v311, v59, v346);
								v348 = fla((fp as u64).wrapping_add(23808), 128);
								v349 = sub_r(v187, splat(1u32 as u32));
								v350 = R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
								ib723cf3a7b4a3d7e(cx, fp.wrapping_add(32256), v311, splat64(v59 as u64), v129, v345, v347, v139, v348, v349, splat(if true { u32::MAX } else { 0 }), orr_r(v350, add_r(v201, splat(1u32 as u32))));
								v354 = bic_r(v311, v292);
								sta_u32(v161, v311, bsl_r(v354, splat(3u32 as u32), splat(4u32 as u32)));
								v357 = and_r(v311, v292);
								v358 = any(&v357);
								if v358 {
									v360 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u32, v77.0[r], v357.0[r])));
									v361 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v357, v59, v360);
									v363 = lda_u32_o(add64(v132, splat64(360u64 as u64)), v357);
									i1547656c7d1c0432(cx, fp.wrapping_add(32256), v357, v361, v363, v139, v215, v201);
									return ;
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

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i909361c01df05b10(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(37888);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20992), v5, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7936), 176);
	v52 = (l64(v51)[first(&v5) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(20992), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(20992), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v5, v92);
			v94 = bic_r(v5, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v99 = if4d177b29973b08b(cx, fp.wrapping_add(20992), v94, v47, v98);
				v100 = mul_r(splat(8u32 as u32), v85);
				v103 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v100, splat(5u32 as u32))));
				v106 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v94, v103), 1);
				v108 = ceq_r(v106, splat(1u32 as u32));
				v109 = and_r(v94, v108);
				v110 = any(&v109);
				if v110 {
					v113 = v99.wrapping_add(372u64);
					v116 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v100, splat(4u32 as u32))));
					v119 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v109, v116), 1);
					{ let b = bits(&v109); let xs = words2(sub_r(splat(4294967295u32 as u32), v119)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v113 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `wv_present`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9095339f280afde0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v166: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i24839cabfd3ab9d8(cx, fp.wrapping_add(14848), v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = i58608e741530d68c(cx, fp.wrapping_add(14848), v98, a0, a1, a3, a5, a6, v83);
							stj_u64(v98, v106, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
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
				v86 = fla((fp as u64).wrapping_add(9728), 128);
				v87 = i98eadd78a1672c92(cx, fp.wrapping_add(14848), v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 2])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v38 as u64))) as *const u32, v179.0[r], v176.0[r])));
										v184 = i936ffcc34030fcc5(cx, fp.wrapping_add(23040), v176, a0, v183);
										v186 = lda_u64_o(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32_o(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 2])))), v176);
										v194 = bsl_r(v176, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90cef786fdfaa2ab(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ia7bca718bfbe23d3(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9136367b18c6d3c8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: i64;
	let mut v115: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v147: u32;
	let mut v143: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v162: u32;
	let mut v137: R<4>;
	let mut v138: u32;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v139: i64;
	let mut v141: R<4>;
	let mut v153: u32;
	let mut v156: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = i936ffcc34030fcc5(cx, fp.wrapping_add(4096), v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, splat(((((v99.wrapping_shr(((4u32.wrapping_mul(v72) as u64)) as u32) as u32)) & 15u32)) as u32)), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v114 = ia48e139383c72acc(cx, fp.wrapping_add(4096), v82, a0, 0u32);
									v115 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v115 > 1u32)) {
										'b27: {
											if v83 {
												v147 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v147)) {
													(v137, v138) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v139 = ia48e139383c72acc(cx, fp.wrapping_add(4096), v82, a0, v138);
														v141 = i683a5532e8ad9779(cx, fp.wrapping_add(4096), v82, 0u64, 0u32, v137, ((v139 as u64)));
														if v83 {
															v153 = v138.wrapping_add(1u32);
															if v83 {
																v156 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v153 < v156)) {
																	(v137, v138) = (v141, v153);
																	continue 'l28;
																} else {
																	v143 = v141;
																	break 'b27;
																}
															} else {
																v143 = v141;
																break 'b27;
															}
														} else {
															v143 = v141;
															break 'b27;
														}
													}
												} else {
													v143 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v143 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v144 = i683a5532e8ad9779(cx, fp.wrapping_add(4096), v82, 0u64, 0u32, v143, 24301u64);
										v145 = v144;
										v126 = v145;
										break 'b22;
									} else {
										v126 = splat64(v114 as u64);
										break 'b22;
									}
								}
								v127 = lo::<2, 4>(v55);
								v129 = i1c1e2874fff9787d(cx, fp.wrapping_add(4096), v82, 0u64, 0u32, v126);
								v130 = i9ce0ba58dd8d3c13(cx, fp.wrapping_add(4096), v82, v23, v127, v129);
								v132 = ceq_r(v130, splat(0u32 as u32));
								v133 = and_r(v82, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v31);
								v135 = orr_r(v30, v133);
								(v119, v120) = (v135, v134);
								break 'b19;
							} else {
								(v119, v120) = (v30, v31);
								break 'b19;
							}
						}
						v121 = bic_r(v41, v119);
						v122 = any(&v121);
						if v122 {
							v162 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v121, v162, v119, v120);
							continue 'l1;
						} else {
							(v34, v35) = (v119, v120);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `wv_ends_here`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i919c6eb12be9d486(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i3ebc425619562a90(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

