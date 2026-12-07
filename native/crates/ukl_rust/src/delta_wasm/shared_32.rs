//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56d88dd5bd7a703e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	ifda0216f638d56dc(cx, fp.wrapping_add(44544), v27, v88.wrapping_sub(v89));
	v92 = fla((fp as u64).wrapping_add(7936), 176);
	v93 = (l64(v92)[first(&v27) & 7] as u64);
	core::ptr::copy((v93 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v95 = ic2c17aa8155b9af3(cx, fp.wrapping_add(44544), v27, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = ib9bd12cf59c960a7(cx, fp.wrapping_add(44544), v27, v95);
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
					id628fe7f4a1af971(cx, fp.wrapping_add(44544), v145, v88, v106, v149.wrapping_sub(v150));
					v154 = (((v149.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v156 = (((v103.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v157 = if4efe24dd03617c6(cx, fp.wrapping_add(44544), v145, v88, v156);
					v158 = i87b0855cf99d6315(cx, fp.wrapping_add(44544), v145, v88, v106);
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
													v227 = i1b29bb8c80bf4452(cx, fp.wrapping_add(44544), v211, v157, v204);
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
												v269 = i8a0e8dc400584b63(cx, fp.wrapping_add(46592), v243, v157, v158, v160, v268, v268);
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
													v316 = i098f858d9f5c66ad(cx, fp.wrapping_add(44544), v295, v157, v158, v160, v290);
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
															v416 = i0d162356438211de(cx, fp.wrapping_add(44544), v412, v157, v158, v160, v375);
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
																								v534 = i8a0e8dc400584b63(cx, fp.wrapping_add(46592), v524, v157, v158, v160, v517, v521);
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
																	v606 = ibe3165bddf80fd75(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 0u32);
																	v607 = (v606 as i32);
																	v608 = ibe3165bddf80fd75(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 1u32);
																	v609 = (v608 as u32);
																	v610 = ceq_r(v558, splat(0u32 as u32));
																	v612 = orr_r(v610, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(splat(v607 as u32).0[r]), vreinterpretq_s32_u32(v559.0[r])); r += 1; } R(_o) }));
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
																	v633 = i0d162356438211de(cx, fp.wrapping_add(44544), v630, v157, v158, v160, v556);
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
																								v752 = i59ea1f512f47d581(cx, fp.wrapping_add(44544), v731, v157, v670);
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
																														v834 = i8a0e8dc400584b63(cx, fp.wrapping_add(46592), v824, v157, v158, v160, v820, v821);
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
														v915 = id9f3ae0ad6bbe324(cx, fp.wrapping_add(44544), v145, v157, v158);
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

/// `bloom_x`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56dee4decd6a28aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `wv_known_mask`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i570f1de959a28ca5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v29 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11)));
					v30 = add_r(a1, splat(v29 as u32));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i571ed4d0f11ca4ff(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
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
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ifda0216f638d56dc(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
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
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				ibee455cb5e74e79b(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(82944);
				i88605c1a09bf3e5a(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				ia435e5af75a61bdd(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				ic8f151805b83817c(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i573e865209649fbd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v23: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i875cd704ee210453(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(2u32 as u32));
					v34 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(3u32 as u32));
					v35 = ie2fb6b4538cf18ab(cx, fp.wrapping_add(8704), v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v39 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v39, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i57bffdae6b672d3b(cx: Cx) {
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
	i571ed4d0f11ca4ff(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i580b9bd53f73b84b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `k0_index_for`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5812c411ed968f42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i592f7daf6074f0a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((v8 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `i128_sub`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i593920390284602e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v0: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	v0 = k;
	v8 = lda_u64(a0, v0);
	v9 = lda_u64(a1, v0);
	v10 = sub64(v8, v9);
	v12 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v13 = v12;
	v15 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v17 = sub64(v13, v15);
	v18 = lda_u64(a0, v0);
	v19 = lda_u64(a1, v0);
	v21 = lt64(v18, v19);
	v22 = bic_r(v0, v21);
	v26 = sub64(v17, cat_w(bsl_r(v22, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v27 = fla((fp as u64).wrapping_add(1536), 16);
	v28 = add64(splat64(a2 as u64), v27);
	stj_u64(v0, v10, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v26, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5951d2ebbed1715c(cx: Cx) {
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
	i877d470108185bae(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `intern_made_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i595e13377bbb1835(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v10: R<2>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v133: u64;
	let mut v134: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v154: bool;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v158: bool;
	let mut v178: u32;
	let mut v160: u64;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v174: u32;
	let mut v172: u32;
	v10 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(40448);
	ifda0216f638d56dc(cx, fp.wrapping_add(23552), v10, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v10) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(23552), v10, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(23552), v10, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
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
			v89 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v10, v96);
			v98 = bic_r(v10, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					'b16: {
						v110 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v111 = if4efe24dd03617c6(cx, fp.wrapping_add(23552), v105, v51, v110);
						v113 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = if4efe24dd03617c6(cx, fp.wrapping_add(23552), v105, v51, v113);
						v115 = (fp as u64).wrapping_add(20224);
						core::ptr::write_bytes((v115 as u64) as *mut u8, 0, 16);
						(((v115 as u64)) as *mut u64).write_unaligned(v114);
						v118 = (fp as u64).wrapping_add(20232);
						v120 = (((v114.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v118 as u64)) as *mut u32).write_unaligned(v120);
						v123 = (((v111.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v124 = v111.wrapping_add(324u64);
						v125 = (((v124 as u64)) as *const u32).read_unaligned();
						if v106 {
							if ((v125 < v123)) {
								(v128, v129) = (v105, v125);
								'l17: loop {
									'b22: {
										v133 = v111.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v129)) as u64)));
										v134 = (((base_on(&v128, (v133 as u64)) as u64)) as *const u64).read_unaligned();
										if ((v134 != 18446744073709551615u64)) {
											break 'b22;
										} else {
											v150 = (((base_on(&v128, (v66.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
											v151 = if4efe24dd03617c6(cx, fp.wrapping_add(23552), v128, v51, v150);
											v152 = fla((fp as u64).wrapping_add(22016), 24);
											v153 = (l64(v152)[first(&v128) & 7] as u64);
											v154 = i62dd4d35a07e87ce(cx, fp.wrapping_add(23552), v128, v111, v151, v129, v153);
											if ((!v154)) {
												break 'b22;
											} else {
												v158 = any(&v128);
												if v158 {
													'b35: {
														v160 = (fp as u64).wrapping_add(23552);
														core::ptr::copy((v115 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
														v162 = fla((fp as u64).wrapping_add(24064), 24);
														cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(22016), &v128, 24);
														v164 = i649cf53a7c784e5c(cx, fp.wrapping_add(26112), v128, v162);
														v165 = (l64(v162)[first(&v128) & 7] as u64);
														v166 = (l64(v164)[first(&v128) & 7] as u64);
														v167 = ie0cf61efe230a5ec(cx, fp.wrapping_add(26112), v128, v160, v165, v166);
														if ((v167 != 4294967295u32)) {
															v174 = v167;
															break 'b35;
														} else {
															v172 = i654c03ab29c60018(cx, fp.wrapping_add(26112), v128, v160, v165, v166);
															v174 = v172;
															break 'b35;
														}
													}
													(((v133 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
													break 'b22;
												} else {
													break 'b22;
												}
											}
										}
									}
									v145 = bic_r(v128, v104);
									v146 = any(&v145);
									if v146 {
										v178 = v129.wrapping_add(1u32);
										if v146 {
											if ((v178 < v123)) {
												(v128, v129) = (v145, v178);
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v137 = bic_r(v105, v104);
					v138 = any(&v137);
					if v138 {
						(((v124 as u64)) as *mut u32).write_unaligned(v123);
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
		}
	}
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5974c0af65f0eeca(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v128: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v132: i32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v159: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v145: bool;
	let mut v155: u32;
	let mut v156: i32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v186: u32;
	let mut v169: bool;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: i64;
	let mut v183: i64;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: bool;
	let mut v198: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: bool;
	let mut v275: bool;
	let mut v251: u32;
	let mut v269: bool;
	let mut v252: u64;
	let mut v256: u16;
	let mut v257: u32;
	let mut v259: u64;
	let mut v265: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v279: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v293: bool;
	let mut v282: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v285: bool;
	let mut v288: bool;
	let mut v379: u32;
	let mut v307: i64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: i64;
	let mut v319: i32;
	let mut v327: u64;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v358: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v360: bool;
	let mut v361: R<2>;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: i64;
	let mut v355: i64;
	let mut v368: u32;
	let mut v371: u32;
	let mut v372: u32;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b33: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b33;
								} else {
									v109 = v93;
									break 'b33;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							'b35: {
								if ((v43 < v45)) {
									(v128, v129) = (v43, v45);
									'l34: loop {
										'b46: {
											v131 = v128.wrapping_add(v129).checked_div(2u32).unwrap_or(0);
											v132 = i62cf25cea3638a7f(cx, fp.wrapping_add(5632), v10, a0, a1, v131, v55);
											if ((v132 < (0i64 as i32))) {
												v140 = v131.wrapping_add(1u32);
												(v143, v144) = (v140, v129);
												break 'b46;
											} else {
												(v143, v144) = (v128, v131);
												break 'b46;
											}
										}
										v145 = any(&v10);
										if v145 {
											if ((v143 < v144)) {
												(v128, v129) = (v143, v144);
												continue 'l34;
											} else {
												v135 = v143;
												break 'b35;
											}
										} else {
											v135 = v143;
											break 'b35;
										}
									}
								} else {
									v135 = v43;
									break 'b35;
								}
							}
							'b48: {
								if ((v135 < v45)) {
									(v152, v153) = (v135, v45);
									'l47: loop {
										'b60: {
											v155 = v152.wrapping_add(v153).checked_div(2u32).unwrap_or(0);
											v156 = i62cf25cea3638a7f(cx, fp.wrapping_add(5632), v10, a0, a1, v155, v55);
											if ((v156 <= (0i64 as i32))) {
												v164 = v155.wrapping_add(1u32);
												(v167, v168) = (v164, v153);
												break 'b60;
											} else {
												(v167, v168) = (v152, v155);
												break 'b60;
											}
										}
										v169 = any(&v10);
										if v169 {
											if ((v167 < v168)) {
												(v152, v153) = (v167, v168);
												continue 'l47;
											} else {
												v159 = v167;
												break 'b48;
											}
										} else {
											v159 = v167;
											break 'b48;
										}
									}
								} else {
									v159 = v135;
									break 'b48;
								}
							}
							'b62: {
								if ((v135 < v159)) {
									(v176, v177) = (v135, v159);
									'l61: loop {
										'b72: {
											v179 = v176.wrapping_add(v177).checked_div(2u32).unwrap_or(0);
											v180 = (((v49 as u64)) as *const u32).read_unaligned();
											v181 = ia1a8bb471547cdc8(cx, fp.wrapping_add(5632), v10, a1, v179, v180);
											v183 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
											if ((v181 < v183)) {
												v198 = v179.wrapping_add(1u32);
												(v201, v202) = (v198, v177);
												break 'b72;
											} else {
												(v201, v202) = (v176, v179);
												break 'b72;
											}
										}
										v203 = any(&v10);
										if v203 {
											if ((v201 < v202)) {
												(v176, v177) = (v201, v202);
												continue 'l61;
											} else {
												v186 = v201;
												break 'b62;
											}
										} else {
											v186 = v201;
											break 'b62;
										}
									}
								} else {
									v186 = v135;
									break 'b62;
								}
							}
							(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
							(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v135);
							(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v186);
							v58 = true;
							break 'b3;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b32: {
				if v47 {
					v214 = 0u32;
					break 'b32;
				} else {
					v212 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v214 = v212;
					break 'b32;
				}
			}
			'b45: {
				if ((0u32 < v214)) {
					(v217, v218, v219) = (0u32, v16, v37);
					'l44: loop {
						'b57: {
							v220 = i1e69263c0adb85d7(cx, fp.wrapping_add(5632), v10, a1, v217);
							v222 = (((v220.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = (v222 == 2u32);
							if v223 {
								v233 = (((v220.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 > v55);
								v237 = v234;
								break 'b57;
							} else {
								v237 = v223;
								break 'b57;
							}
						}
						'b69: {
							if v237 {
								v239 = v220.wrapping_add(8u64);
								v243 = (((v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((v49 as u64)) as *const u32).read_unaligned();
								v246 = (v244 == v245);
								v249 = v246;
								break 'b69;
							} else {
								v249 = v237;
								break 'b69;
							}
						}
						'b77: {
							if v56 {
								v275 = v249;
								break 'b77;
							} else {
								v275 = v56;
								break 'b77;
							}
						}
						'b83: {
							if v275 {
								v251 = 0u32;
								'l82: loop {
									v252 = v220.wrapping_add(8u64);
									v256 = (((v252.wrapping_add(((2u32.wrapping_mul(v251) as u64))) as u64)) as *const u16).read_unaligned();
									v257 = (v256 as u32);
									v259 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v265 = (v257 == ((((v259.wrapping_shr(((4u32.wrapping_mul(v251) as u64)) as u32) as u32)) & 15u32)));
									v266 = bic_r(v10, v218);
									v267 = any(&v266);
									if v267 {
										v279 = v251.wrapping_add(1u32);
										if v267 {
											'b99: {
												v282 = (v279 < v55);
												if v282 {
													v285 = if any(&v266) { v265 } else { v282 };
													v288 = v285;
													break 'b99;
												} else {
													v288 = v282;
													break 'b99;
												}
											}
											if v288 {
												v251 = v279;
												continue 'l82;
											} else {
												v269 = v265;
												break 'b83;
											}
										} else {
											v269 = v265;
											break 'b83;
										}
									} else {
										v269 = v265;
										break 'b83;
									}
								}
							} else {
								v269 = v249;
								break 'b83;
							}
						}
						'b90: {
							v270 = bic_r(v10, v218);
							if ((!v269)) {
								(v295, v296) = (v218, v219);
								break 'b90;
							} else {
								v293 = any(&v270);
								if v293 {
									'b102: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											i2ad84f4640bff859(cx, fp.wrapping_add(5632), v270, a0, v220);
											break 'b102;
										} else {
											v307 = (v220 as i64);
											v311 = (v307.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v312 = a0.wrapping_add(340u64);
											v313 = v311.wrapping_add(40u32);
											v316 = (((v313 & ((!3u32)))) as i64);
											v319 = (((v48.wrapping_add(((v313 as u64))) as u64)) as *const i32).read_unaligned();
											(((v312 as u64)) as *mut u32).write_unaligned(((v316.wrapping_add((((v319 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v327 = a0.wrapping_add(332u64);
											v331 = (((v48.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v327 as u64)) as *mut u32).write_unaligned(v331);
											break 'b102;
										}
									}
									'b111: {
										v335 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v336 = a0.wrapping_add(332u64);
										v337 = (((v336 as u64)) as *const u32).read_unaligned();
										if v293 {
											if ((v335 < v337)) {
												(v339, v340) = (v335, v337);
												'l112: loop {
													'b115: {
														v342 = v339.wrapping_add(v340).checked_div(2u32).unwrap_or(0);
														v344 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v346 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v351 = (((v344.wrapping_add(((v346.wrapping_add(4u32.wrapping_mul(v342)) as u64))) as u64)) as *const u32).read_unaligned();
														v352 = (((v49 as u64)) as *const u32).read_unaligned();
														v353 = ia1a8bb471547cdc8(cx, fp.wrapping_add(5632), v270, a1, v351, v352);
														v355 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
														if ((v353 < v355)) {
															v368 = v342.wrapping_add(1u32);
															(v371, v372) = (v368, v340);
															break 'b115;
														} else {
															(v371, v372) = (v339, v342);
															break 'b115;
														}
													}
													if v293 {
														if ((v371 < v372)) {
															(v339, v340) = (v371, v372);
															continue 'l112;
														} else {
															v358 = v371;
															break 'b111;
														}
													} else {
														v358 = v371;
														break 'b111;
													}
												}
											} else {
												v358 = v335;
												break 'b111;
											}
										} else {
											v358 = v335;
											break 'b111;
										}
									}
									(((v336 as u64)) as *mut u32).write_unaligned(v358);
									v360 = if any(&v270) { true } else { v219 };
									v361 = orr_r(v218, v270);
									(v295, v296) = (v361, v360);
									break 'b90;
								} else {
									(v295, v296) = (v218, v219);
									break 'b90;
								}
							}
						}
						v297 = bic_r(v10, v295);
						v298 = any(&v297);
						if v298 {
							v379 = v217.wrapping_add(1u32);
							if v298 {
								if ((v379 < v214)) {
									(v217, v218, v219) = (v379, v295, v296);
									continue 'l44;
								} else {
									(v225, v226) = (v295, v296);
									break 'b45;
								}
							} else {
								(v225, v226) = (v295, v296);
								break 'b45;
							}
						} else {
							(v225, v226) = (v295, v296);
							break 'b45;
						}
					}
				} else {
					(v225, v226) = (v16, v37);
					break 'b45;
				}
			}
			v227 = bic_r(v10, v225);
			v228 = if any(&v227) { false } else { v226 };
			v58 = v228;
			break 'b3;
		}
	}
	return v58;
}

/// `clif_f17_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i598e6262a61fcdcd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = i1b0aca9a8d57514d(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `runs_same`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i599a6b90bf4734b5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = iedd7398fd8dc28ae(cx, fp.wrapping_add(2048), v15, a0, a1, v16);
				v20 = ib01055a7eb5277cd(cx, fp.wrapping_add(2048), v15, a0, a2, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `k0_relation`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i599c2f1963226ce7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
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
		v10 = i2f37f2ce09559fee(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v13)] as u32));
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
			v24 = i92ee6450c0ea9ea1(cx, fp.wrapping_add(2048), v21, a0, v10);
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

/// `merge_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i59a0492bcfcc7b88(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: R<4>;
	let mut v120: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(63488);
	ifda0216f638d56dc(cx, fp.wrapping_add(46592), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46592), v7, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46592), v7, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words2(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(66560);
			ibee455cb5e74e79b(cx, fp.wrapping_add(46592), v7, v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(49664);
			i7c01ab7a53887ba9(cx, fp.wrapping_add(46592), v7, v132, v129, v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v140);
			v142 = fla((fp as u64).wrapping_add(34816), 64);
			v143 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v145 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v147 = lda_u32_o(add64(v145, splat64(4u64 as u64)), v7);
			v148 = (fp as u64).wrapping_add(39168);
			v149 = (fp as u64).wrapping_add(72704);
			i88605c1a09bf3e5a(cx, fp.wrapping_add(46592), v7, splat64(v141 as u64), v123, v147, v148.wrapping_sub(v149));
			v152 = fla((fp as u64).wrapping_add(39168), 104);
			i61a790fb15946d31(cx, fp.wrapping_add(46592), v7, v123, v142, v152, v80, a30, a31, a28);
			return ;
		}
	}
}

