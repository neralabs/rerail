//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0f0c92ab405394c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v86: u32;
	let mut v119: u32;
	let mut v122: i64;
	let mut v125: i32;
	let mut v129: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v158: bool;
	let mut v273: bool;
	let mut v103: u32;
	let mut v111: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v275: R<1>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v286: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v186: bool;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v292: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v304: R<1>;
	let mut v305: u64;
	let mut v306: u32;
	let mut v308: u64;
	let mut v310: R<1>;
	let mut v312: u32;
	let mut v313: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v328: u64;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v338: R<1>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v395: R<1>;
	let mut v396: u64;
	let mut v397: u32;
	let mut v399: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u32;
	let mut v421: u32;
	let mut v428: R<1>;
	let mut v429: u64;
	let mut v430: u32;
	let mut v432: u64;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v849: bool;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v213: R<1>;
	let mut v214: u64;
	let mut v215: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u32;
	let mut v232: u32;
	let mut v233: u32;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v341: u32;
	let mut v439: u64;
	let mut v440: i64;
	let mut v441: i64;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v346: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: u64;
	let mut v450: i64;
	let mut v451: u64;
	let mut v452: i64;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v838: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: u64;
	let mut v862: u64;
	let mut v863: u32;
	let mut v864: R<1>;
	let mut v868: R<1>;
	let mut v869: u64;
	let mut v870: u32;
	let mut v872: u64;
	let mut v874: u64;
	let mut v876: u64;
	let mut v878: u64;
	let mut v880: u64;
	let mut v882: u64;
	let mut v884: u64;
	let mut v886: u32;
	let mut v887: u32;
	let mut v888: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v349: u32;
	let mut v350: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v461: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u32;
	let mut v484: R<1>;
	let mut v485: u64;
	let mut v486: u32;
	let mut v487: u32;
	let mut v489: R<2>;
	let mut v491: u64;
	let mut v493: u64;
	let mut v495: u64;
	let mut v497: u64;
	let mut v499: u64;
	let mut v501: u32;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v897: R<1>;
	let mut v899: u32;
	let mut v903: R<1>;
	let mut v904: u32;
	let mut v912: u64;
	let mut v914: u32;
	let mut v915: u32;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v525: R<2>;
	let mut v535: R<2>;
	let mut v527: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v530: u64;
	let mut v533: R<2>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v931: R<1>;
	let mut v933: R<1>;
	let mut v935: u64;
	let mut v936: u32;
	let mut v937: u64;
	let mut v938: u32;
	let mut v945: R<1>;
	let mut v946: u32;
	let mut v954: u64;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v796: R<1>;
	let mut v800: R<1>;
	let mut v805: u32;
	let mut v806: u32;
	let mut v807: u32;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v966: R<1>;
	let mut v543: u32;
	let mut v544: bool;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v824: u32;
	let mut v825: u32;
	let mut v826: u32;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v557: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v588: R<2>;
	let mut v590: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v593: R<1>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v681: u32;
	let mut v682: u32;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v607: bool;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v707: u64;
	let mut v710: R<2>;
	let mut v711: R<1>;
	let mut v713: u32;
	let mut v714: u32;
	let mut v721: R<1>;
	let mut v722: u32;
	let mut v730: u64;
	let mut v733: u64;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v677: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: u32;
	let mut v745: u32;
	let mut v752: R<1>;
	let mut v753: u32;
	let mut v761: u64;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v767: R<1>;
	let mut v628: u32;
	let mut v629: u32;
	let mut v636: R<1>;
	let mut v637: u64;
	let mut v638: u32;
	let mut v639: u32;
	let mut v640: u32;
	let mut v643: u64;
	let mut v646: u64;
	let mut v650: u32;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v770: bool;
	let mut v771: u64;
	let mut v772: u64;
	let mut v654: R<2>;
	let mut v664: R<2>;
	let mut v656: u64;
	let mut v657: u64;
	let mut v658: u64;
	let mut v659: u64;
	let mut v662: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v665: R<2>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v673: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v55)) {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = (cx.fp as u64).wrapping_add(12544);
							i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64).wrapping_add(62464);
							core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
							v91 = (cx.fp as u64).wrapping_add(57344);
							core::ptr::copy((v50 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
							v93 = (cx.fp as u64).wrapping_add(57392);
							v94 = (((v93 as u64)) as *const u32).read_unaligned();
							ife413bfecba9f0cb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32)));
							if v76 {
								v103 = v86.wrapping_add(1u32);
								if v76 {
									if ((v103 < 2u32)) {
										v86 = v103;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v76 {
					v111 = v75.wrapping_add(1u32);
					if v76 {
						if ((v111 < v55)) {
							v75 = v111;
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
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v57 == 2u32)) {
		v119 = v80.wrapping_add(8u32);
		v122 = (((v119 & ((!3u32)))) as i64);
		v125 = (((a1.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
		v129 = (v122.wrapping_add((((v125 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v153, v154, v155, v156, v157) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), v20);
		'l11: loop {
			v158 = any(&v153);
			if v158 {
				v161 = clt_r(v154, splat(v59 as u32));
				v162 = and_r(v153, v161);
				v163 = any(&v162);
				if v163 {
					v168 = add_r(add_r(splat(v129 as u32), mul_r(v154, splat(24u32 as u32))), splat(16u32 as u32));
					v171 = cat_w(and_r(v168, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v162, v168), 1);
					v179 = bsl_r(v162, (lo::<1, 2>(add64(v171, mul64(sx64(v174), splat64((8i64 as i64) as u64))))), v155);
					(v182, v183, v184, v185) = (v162, splat(0u32 as u32), v156, v157);
					'l34: loop {
						'b48: {
							v186 = any(&v182);
							if v186 {
								v194 = clt_r(v183, splat(v61 as u32));
								v195 = and_r(v182, v194);
								v196 = any(&v195);
								if v196 {
									v200 = add_r(v179, mul_r(v183, splat(64u32 as u32)));
									v201 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v201 as u64) as *mut u8, 104);
									v203 = (cx.fp as u64).wrapping_add(57384);
									v204 = (((v203 as u64)) as *const u32).read_unaligned();
									v205 = (cx.fp as u64).wrapping_add(57440);
									v206 = (((v205 as u64)) as *const u32).read_unaligned();
									v213 = bsl_r(v195, add_r(splat(v204 as u32), mul_r(add_r(mul_r(add_r(mul_r(v154, splat(v206 as u32)), v183), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v184);
									v214 = (cx.fp as u64).wrapping_add(67840);
									v215 = (words1(v213)[first(&v195) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v51, v215);
									v217 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v217 as u64) as *const u8, (v214 as u64) as *mut u8, 88);
									v219 = (cx.fp as u64).wrapping_add(59904);
									ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v214, 4294967295u32);
									v221 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 248);
									v223 = (cx.fp as u64).wrapping_add(57856);
									i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v219);
									v225 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v225 as u64) as *const u8, (v223 as u64) as *mut u8, 64);
									v227 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v223 as u64) as *const u8, (v227 as u64) as *mut u8, 64);
									v229 = (cx.fp as u64).wrapping_add(13312);
									core::ptr::copy((v227 as u64) as *const u8, (v229 as u64) as *mut u8, 64);
									v231 = (words1(v200)[first(&v195) & 7] as u32);
									v232 = (words1(v154)[first(&v195) & 7] as u32);
									v233 = (words1(v183)[first(&v195) & 7] as u32);
									v234 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v195, a1, v50, v231, v229, 0u32, v232, 0u32, v233, a2);
									v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
									v237 = and_r(v195, v236);
									v238 = orr_r(v185, v237);
									v239 = bic_r(v195, v238);
									v240 = any(&v239);
									if v240 {
										v244 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
										(v182, v183, v184, v185) = (v239, v244, v213, v238);
										continue 'l34;
									} else {
										(v188, v189) = (v238, v213);
										break 'b48;
									}
								} else {
									(v188, v189) = (v185, v184);
									break 'b48;
								}
							} else {
								(v188, v189) = (v185, v184);
								break 'b48;
							}
						}
						v190 = bic_r(v162, v188);
						v191 = any(&v190);
						if v191 {
							v248 = bsl_r(v190, add_r(v154, splat(1u32 as u32)), v154);
							(v153, v154, v155, v156, v157) = (v190, v248, v179, v189, v188);
							continue 'l11;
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
		}
	} else {
		v131 = v80.wrapping_add(32u32);
		v132 = (!7u32);
		v134 = (((v131 & v132)) as i64);
		v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
		v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v142 = v80.wrapping_add(40u32);
		v144 = (((v142 & v132)) as i64);
		v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
		v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
		'l12: loop {
			'b29: {
				v273 = any(&v251);
				if v273 {
					v280 = clt_r(v252, splat(v59 as u32));
					v281 = and_r(v251, v280);
					v282 = any(&v281);
					if v282 {
						'b52: {
							v286 = add_r(splat(v141 as u32), mul_r(v252, splat(136u32 as u32)));
							if ((v57 == 3u32)) {
								'b49: {
									v290 = add_r(splat(v55 as u32), v252);
									v291 = (cx.fp as u64).wrapping_add(13568);
									v292 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v292 as u64) as *mut u8, 104);
									v294 = (cx.fp as u64).wrapping_add(57384);
									v295 = (((v294 as u64)) as *const u32).read_unaligned();
									v296 = (cx.fp as u64).wrapping_add(57440);
									v297 = (((v296 as u64)) as *const u32).read_unaligned();
									v304 = bsl_r(v281, add_r(splat(v295 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v297 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
									v305 = (cx.fp as u64).wrapping_add(17664);
									v306 = (words1(v304)[first(&v281) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v51, v306);
									v308 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v308 as u64) as *const u8, (v305 as u64) as *mut u8, 88);
									v310 = add_r(splat(v59 as u32), v290);
									core::ptr::copy((v50 as u64) as *const u8, (v292 as u64) as *mut u8, 104);
									v312 = (((v294 as u64)) as *const u32).read_unaligned();
									v313 = (((v296 as u64)) as *const u32).read_unaligned();
									v320 = bsl_r(v281, add_r(splat(v312 as u32), mul_r(add_r(mul_r(add_r(mul_r(v310, splat(v313 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v254);
									v321 = add_r(v320, splat(56u32 as u32));
									v324 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v281, v321), 1);
									v325 = (cx.fp as u64).wrapping_add(15616);
									v326 = (words1(v324)[first(&v281) & 7] as u32);
									idd9bf01f55198729(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v305, v326);
									v328 = (cx.fp as u64).wrapping_add(80896);
									core::ptr::copy((v328 as u64) as *const u8, (v325 as u64) as *mut u8, 64);
									core::ptr::copy((v325 as u64) as *const u8, (v291 as u64) as *mut u8, 64);
									v331 = add_r(v286, splat(8u32 as u32));
									v332 = (((v291 as u64)) as *const u32).read_unaligned();
									if ((v332 == 5u32)) {
										v336 = bsl_r(v281, splat(2u32 as u32), v255);
										v340 = v336;
										break 'b49;
									} else {
										v338 = bsl_r(v281, splat(0u32 as u32), v255);
										v340 = v338;
										break 'b49;
									}
								}
								'b66: {
									v341 = (((v291 as u64)) as *const u32).read_unaligned();
									if ((v341 == 5u32)) {
										v344 = bsl_r(v281, v290, v256);
										v348 = v344;
										break 'b66;
									} else {
										v346 = bsl_r(v281, splat(0u32 as u32), v256);
										v348 = v346;
										break 'b66;
									}
								}
								v349 = (words1(v331)[first(&v281) & 7] as u32);
								v350 = (words1(v340)[first(&v281) & 7] as u32);
								v351 = (words1(v252)[first(&v281) & 7] as u32);
								v352 = (words1(v348)[first(&v281) & 7] as u32);
								v353 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, a1, v50, v349, v291, v350, v351, v352, 0u32, a2);
								v355 = ceq_r(v353, R([vdupq_n_u32(0); 1]));
								v356 = and_r(v281, v355);
								v357 = orr_r(v257, v356);
								(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v357, v304, v320, v340, v348, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b52;
							} else {
								if v282 {
									'b61: {
										v382 = (cx.fp as u64).wrapping_add(13312);
										v383 = (cx.fp as u64).wrapping_add(57344);
										core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
										v385 = (cx.fp as u64).wrapping_add(57384);
										v386 = (((v385 as u64)) as *const u32).read_unaligned();
										v387 = (cx.fp as u64).wrapping_add(57440);
										v388 = (((v387 as u64)) as *const u32).read_unaligned();
										v395 = bsl_r(v281, add_r(splat(v386 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v388 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v258);
										v396 = (cx.fp as u64).wrapping_add(67840);
										v397 = (words1(v395)[first(&v281) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v51, v397);
										v399 = (cx.fp as u64).wrapping_add(76288);
										core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
										v401 = (cx.fp as u64).wrapping_add(59904);
										ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v396, 4294967295u32);
										v403 = (cx.fp as u64).wrapping_add(88064);
										core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
										v405 = (cx.fp as u64).wrapping_add(57856);
										i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v401);
										v407 = (cx.fp as u64).wrapping_add(85504);
										core::ptr::copy((v407 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
										v409 = (cx.fp as u64).wrapping_add(70656);
										core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
										v411 = (cx.fp as u64).wrapping_add(15360);
										core::ptr::copy((v409 as u64) as *const u8, (v411 as u64) as *mut u8, 64);
										core::ptr::copy((v411 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
										v414 = (cx.fp as u64).wrapping_add(17408);
										core::ptr::copy((v382 as u64) as *const u8, (v414 as u64) as *mut u8, 64);
										v416 = (cx.fp as u64).wrapping_add(19456);
										core::ptr::copy((v382 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
										v418 = (cx.fp as u64).wrapping_add(22528);
										core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
										v420 = (((v385 as u64)) as *const u32).read_unaligned();
										v421 = (((v387 as u64)) as *const u32).read_unaligned();
										v428 = bsl_r(v281, add_r(splat(v420 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v421 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v259);
										v429 = (cx.fp as u64).wrapping_add(25344);
										v430 = (words1(v428)[first(&v281) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v51, v430);
										v432 = (cx.fp as u64).wrapping_add(60928);
										core::ptr::copy((v432 as u64) as *const u8, (v429 as u64) as *mut u8, 88);
										core::ptr::copy((v429 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
										v435 = ic38a317ea92a0941(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, splat64(v49 as u64), splat(v59 as u32), v252);
										v436 = (v63 > 16u32);
										if v436 {
											v439 = (cx.fp as u64).wrapping_add(22536);
											v440 = (((v439 as u64)) as *const i64).read_unaligned();
											v441 = (((v418 as u64)) as *const i64).read_unaligned();
											v443 = bsl_r(v281, splat(if ((v440 >= v441)) { u32::MAX } else { 0 }), splat(if v436 { u32::MAX } else { 0 }));
											v446 = v443;
											break 'b61;
										} else {
											v446 = splat(if v436 { u32::MAX } else { 0 });
											break 'b61;
										}
									}
									'b73: {
										v447 = v446;
										v448 = and_r(v281, v447);
										v449 = (cx.fp as u64).wrapping_add(22536);
										v450 = (((base_on(&v448, (v449 as u64)) as u64)) as *const i64).read_unaligned();
										v451 = (v450 as u64);
										v452 = (((base_on(&v448, (v418 as u64)) as u64)) as *const i64).read_unaligned();
										v457 = and_r(v446, splat(if ((v451.wrapping_sub(((v452 as u64))) >= 262144u64)) { u32::MAX } else { 0 }));
										v458 = and_r(v281, v457);
										v459 = any(&v458);
										if v459 {
											'b77: {
												v461 = (cx.fp as u64).wrapping_add(28928);
												core::ptr::write_bytes((v461 as u64) as *mut u8, 0, 12);
												(((v461 as u64)) as *mut u32).write_unaligned(1u32);
												v464 = (cx.fp as u64).wrapping_add(28932);
												(((v464 as u64)) as *mut u32).write_unaligned(3u32);
												v466 = (cx.fp as u64).wrapping_add(28936);
												(((v466 as u64)) as *mut u32).write_unaligned(4u32);
												v468 = (cx.fp as u64).wrapping_add(29440);
												core::ptr::write_bytes((v468 as u64) as *mut u8, 0, 12);
												(((v468 as u64)) as *mut u32).write_unaligned(3u32);
												v471 = (cx.fp as u64).wrapping_add(29444);
												(((v471 as u64)) as *mut u32).write_unaligned(4u32);
												v473 = (cx.fp as u64).wrapping_add(29448);
												(((v473 as u64)) as *mut u32).write_unaligned(6u32);
												core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
												v476 = (((v385 as u64)) as *const u32).read_unaligned();
												v477 = (((v387 as u64)) as *const u32).read_unaligned();
												v484 = bsl_r(v458, add_r(splat(v476 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v477 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v260);
												v485 = (cx.fp as u64).wrapping_add(40192);
												v486 = (words1(v252)[first(&v458) & 7] as u32);
												v487 = (words1(v484)[first(&v458) & 7] as u32);
												i67c16e9b4b9fd59c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, a0, v486, 0u32, v63, v487);
												v489 = fla((cx.fp as u64).wrapping_add(80384), 88);
												{ let f = at((cx.fp as u64).wrapping_add(80384), iota(0), 88); core::ptr::copy(f[first(&v458) & 7] as *const u8, (v485 as u64) as *mut u8, 88); }
												v491 = (cx.fp as u64).wrapping_add(32256);
												ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, v485, 4294967295u32);
												v493 = (cx.fp as u64).wrapping_add(72704);
												core::ptr::copy((v493 as u64) as *const u8, (v491 as u64) as *mut u8, 248);
												v495 = (cx.fp as u64).wrapping_add(30208);
												i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, v491);
												v497 = (cx.fp as u64).wrapping_add(70144);
												core::ptr::copy((v497 as u64) as *const u8, (v495 as u64) as *mut u8, 64);
												v499 = (cx.fp as u64).wrapping_add(57344);
												core::ptr::copy((v495 as u64) as *const u8, (v499 as u64) as *mut u8, 64);
												v501 = (((v499 as u64)) as *const u32).read_unaligned();
												if ((v501 == 0u32)) {
													v525 = bsl_w(v458, splat64(0u64 as u64), v261);
													v535 = v525;
													break 'b77;
												} else {
													v527 = (cx.fp as u64).wrapping_add(57392);
													v528 = (((v527 as u64)) as *const u64).read_unaligned();
													v529 = (cx.fp as u64).wrapping_add(57400);
													v530 = (((v529 as u64)) as *const u64).read_unaligned();
													v533 = bsl_w(v458, splat64(8u64.wrapping_mul(v528.wrapping_add(v530)) as u64), v261);
													v535 = v533;
													break 'b77;
												}
											}
											'b86: {
												v536 = bsl_w(v458, v535, v262);
												v537 = add64(v536, splat64(128u64 as u64));
												v538 = cne_r(v435, splat(0u32 as u32));
												v539 = v538;
												v540 = and_r(v458, v539);
												v541 = any(&v540);
												if v541 {
													v543 = (words1(v252)[first(&v540) & 7] as u32);
													v544 = i7e349b1cbc8ea9fe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v540, a0, v543, v63);
													v545 = bsl_r(v540, splat(if v544 { u32::MAX } else { 0 }), v538);
													v548 = v545;
													break 'b86;
												} else {
													v548 = v538;
													break 'b86;
												}
											}
											(v550, v551, v552, v553, v554, v555, v556) = (v458, splat(0u32 as u32), v263, v264, v265, v537, splat(3u32 as u32));
											'l89: loop {
												'b95: {
													v557 = any(&v550);
													if v557 {
														v567 = clt_r(v551, splat(3u32 as u32));
														v568 = and_r(v550, v567);
														v569 = any(&v568);
														if v569 {
															'b101: {
																v572 = cgt_r(v551, splat(0u32 as u32));
																v574 = and_r(v572, ceq_r(v435, splat(0u32 as u32)));
																v575 = ceq_r(v551, splat(1u32 as u32));
																v580 = orr_r(v574, and_r(and_r(v575, cne_r(v435, splat(2u32 as u32))), v548));
																v581 = and_r(v568, v580);
																v582 = bic_r(v568, v581);
																v583 = bic_r(v582, v257);
																v584 = any(&v583);
																if v584 {
																	v588 = mul64(cat_w(v551, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v590 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v583, v551), 4);
																	(v601, v602, v603, v604, v605, v606) = (v583, v590, v552, v553, v554, splat64(0u64 as u64));
																	'l100: loop {
																		'b112: {
																			v607 = any(&v601);
																			if v607 {
																				v620 = ld_u32((0u64.wrapping_add((v468 as u64))) as *const u8, ix_on(v601, v551), 4);
																				v622 = clt_r(v602, v620);
																				v623 = and_r(v601, v622);
																				v624 = any(&v623);
																				if v624 {
																					'b118: {
																						core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
																						v628 = (((v385 as u64)) as *const u32).read_unaligned();
																						v629 = (((v387 as u64)) as *const u32).read_unaligned();
																						v636 = bsl_r(v623, add_r(splat(v628 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v629 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v602), splat(128u32 as u32))), v603);
																						v637 = (cx.fp as u64).wrapping_add(54016);
																						v638 = (words1(v252)[first(&v623) & 7] as u32);
																						v639 = (words1(v602)[first(&v623) & 7] as u32);
																						v640 = (words1(v636)[first(&v623) & 7] as u32);
																						i67c16e9b4b9fd59c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, a0, v638, v639, v63, v640);
																						{ let f = at((cx.fp as u64).wrapping_add(80384), iota(0), 88); core::ptr::copy(f[first(&v623) & 7] as *const u8, (v637 as u64) as *mut u8, 88); }
																						v643 = (cx.fp as u64).wrapping_add(46080);
																						ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, v637, 4294967295u32);
																						core::ptr::copy((v493 as u64) as *const u8, (v643 as u64) as *mut u8, 248);
																						v646 = (cx.fp as u64).wrapping_add(44032);
																						i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, v643);
																						core::ptr::copy((v497 as u64) as *const u8, (v646 as u64) as *mut u8, 64);
																						core::ptr::copy((v646 as u64) as *const u8, (v499 as u64) as *mut u8, 64);
																						v650 = (((v499 as u64)) as *const u32).read_unaligned();
																						if ((v650 == 0u32)) {
																							v654 = bsl_w(v623, splat64(0u64 as u64), v604);
																							v664 = v654;
																							break 'b118;
																						} else {
																							v656 = (cx.fp as u64).wrapping_add(57392);
																							v657 = (((v656 as u64)) as *const u64).read_unaligned();
																							v658 = (cx.fp as u64).wrapping_add(57400);
																							v659 = (((v658 as u64)) as *const u64).read_unaligned();
																							v662 = bsl_w(v623, splat64(8u64.wrapping_mul(v657.wrapping_add(v659)) as u64), v604);
																							v664 = v662;
																							break 'b118;
																						}
																					}
																					v665 = bsl_w(v623, v664, v605);
																					v668 = bsl_w(v623, add64(v606, add64(v665, splat64(128u64 as u64))), v606);
																					v669 = bic_r(v623, v257);
																					v670 = any(&v669);
																					if v670 {
																						v673 = bsl_r(v669, add_r(v602, splat(1u32 as u32)), v602);
																						(v601, v602, v603, v604, v605, v606) = (v669, v673, v636, v664, v665, v668);
																						continue 'l100;
																					} else {
																						(v609, v610, v611, v612) = (v668, v636, v664, v665);
																						break 'b112;
																					}
																				} else {
																					(v609, v610, v611, v612) = (v606, v603, v604, v605);
																					break 'b112;
																				}
																			} else {
																				(v609, v610, v611, v612) = (v606, v603, v604, v605);
																				break 'b112;
																			}
																		}
																		v614 = lt64(v609, v555);
																		v615 = and_r(v583, v614);
																		v616 = bsl_w(v615, v609, v555);
																		v617 = bsl_r(v615, v551, v556);
																		(v593, v594, v595, v596, v597) = (v610, v611, v612, v616, v617);
																		break 'b101;
																	}
																} else {
																	(v593, v594, v595, v596, v597) = (v552, v553, v554, v555, v556);
																	break 'b101;
																}
															}
															v598 = bic_r(v568, v257);
															v599 = any(&v598);
															if v599 {
																v677 = bsl_r(v598, add_r(v551, splat(1u32 as u32)), v551);
																(v550, v551, v552, v553, v554, v555, v556) = (v598, v677, v593, v594, v595, v596, v597);
																continue 'l89;
															} else {
																(v559, v560, v561, v562) = (v597, v593, v594, v595);
																break 'b95;
															}
														} else {
															(v559, v560, v561, v562) = (v556, v552, v553, v554);
															break 'b95;
														}
													} else {
														(v559, v560, v561, v562) = (v556, v552, v553, v554);
														break 'b95;
													}
												}
												v563 = bic_r(v458, v257);
												v564 = any(&v563);
												if v564 {
													core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
													v681 = (((v385 as u64)) as *const u32).read_unaligned();
													v682 = (((v387 as u64)) as *const u32).read_unaligned();
													v689 = bsl_r(v563, add_r(splat(v681 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v682 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v266);
													v690 = add_r(v689, splat(88u32 as u32));
													v693 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v563, v690), 1);
													v694 = cne_r(v693, splat(0u32 as u32));
													v695 = clt_r(v559, splat(3u32 as u32));
													v696 = ceq_r(v559, splat(1u32 as u32));
													v702 = and_r(v695, ceq_r(and_r(and_r(v696, cne_r(v435, splat(2u32 as u32))), v694), R([vdupq_n_u32(0); 1])));
													v703 = and_r(v563, v702);
													v704 = any(&v703);
													if v704 {
														'b113: {
															v707 = (cx.fp as u64).wrapping_add(43520);
															v710 = add64(splat64(v461 as u64), mul64(cat_w(v559, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v711 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v703, v559), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
															v713 = (((v385 as u64)) as *const u32).read_unaligned();
															v714 = (((v387 as u64)) as *const u32).read_unaligned();
															v721 = bsl_r(v703, add_r(splat(v713 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v714 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v711), splat(128u32 as u32))), v267);
															v722 = (words1(v721)[first(&v703) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v51, v722);
															core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
															ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v396, 4294967295u32);
															core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
															i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v401);
															core::ptr::copy((v407 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
															core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
															v730 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v409 as u64) as *const u8, (v730 as u64) as *mut u8, 64);
															core::ptr::copy((v730 as u64) as *const u8, (v707 as u64) as *mut u8, 64);
															v733 = (cx.fp as u64).wrapping_add(47616);
															v734 = v696;
															v735 = and_r(v703, v734);
															v736 = bic_r(v703, v734);
															v737 = bsl_w(v735, splat64(v707 as u64), v268);
															v738 = any(&v736);
															if v738 {
																v741 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v736, v559), 4);
																v742 = add_r(v741, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
																v744 = (((v385 as u64)) as *const u32).read_unaligned();
																v745 = (((v387 as u64)) as *const u32).read_unaligned();
																v752 = bsl_r(v736, add_r(splat(v744 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v745 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v742), splat(128u32 as u32))), v269);
																v753 = (words1(v752)[first(&v736) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v51, v753);
																core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
																ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v396, 4294967295u32);
																core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
																i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v401);
																core::ptr::copy((v407 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
																core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
																v761 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v409 as u64) as *const u8, (v761 as u64) as *mut u8, 64);
																v763 = bsl_w(v736, splat64(v761 as u64), v737);
																(v766, v767) = (v763, v752);
																break 'b113;
															} else {
																(v766, v767) = (v737, v269);
																break 'b113;
															}
														}
														{ let f = l64(v766); core::ptr::copy(f[first(&v703) & 7] as *const u8, (v733 as u64) as *mut u8, 64); }
														v770 = (words1(cne_r(v559, splat(1u32 as u32)))[first(&v703) & 7] != 0);
														v771 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, v707, v733, v770);
														v772 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, v382, v382, false);
														if ((v771 < v772)) {
															core::ptr::copy((v707 as u64) as *const u8, (v414 as u64) as *mut u8, 64);
															core::ptr::copy((v733 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
															v778 = bsl_r(v736, splat(18u32 as u32), bsl_r(v735, splat(0u32 as u32), v270));
															v779 = bsl_r(v703, v778, splat(0u32 as u32));
															v781 = ceq_r(v559, splat(0u32 as u32));
															v782 = and_r(v703, v781);
															v783 = bic_r(v703, v781);
															v785 = bsl_r(v783, splat(1u32 as u32), bsl_r(v782, splat(0u32 as u32), v271));
															v786 = bsl_r(v703, v785, splat(0u32 as u32));
															v787 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v703, v559), 4);
															v788 = bsl_r(v703, v787, splat(0u32 as u32));
															v789 = bsl_r(v735, splat(0u32 as u32), v272);
															v790 = ld_u32(base_on(&v736, 0u64.wrapping_add((v461 as u64))), ix_on(v736, v559), 4);
															v792 = bsl_r(v736, add_r(v790, splat(1u32 as u32)), v789);
															v793 = bsl_r(v703, v792, splat(0u32 as u32));
															(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (v779, v786, v788, v793, v484, v535, v536, v560, v561, v562, v689, v721, v766, v767, v778, v785, v792);
															break 'b73;
														} else {
															(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v484, v535, v536, v560, v561, v562, v689, v721, v766, v767, v270, v271, v272);
															break 'b73;
														}
													} else {
														(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v484, v535, v536, v560, v561, v562, v689, v267, v268, v269, v270, v271, v272);
														break 'b73;
													}
												} else {
													(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v484, v535, v536, v560, v561, v562, v266, v267, v268, v269, v270, v271, v272);
													break 'b73;
												}
											}
										} else {
											(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
											break 'b73;
										}
									}
									v522 = bic_r(v281, v257);
									v523 = any(&v522);
									if v523 {
										v796 = add_r(v286, splat(0u32 as u32));
										{ let i = words1(v796); stj_u32(v522, v505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v800 = add_r(v286, splat(4u32 as u32));
										{ let i = words1(v800); stj_u32(v522, v506, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v805 = (words1(add_r(v286, splat(8u32 as u32)))[first(&v522) & 7] as u32);
										v806 = (words1(v252)[first(&v522) & 7] as u32);
										v807 = (words1(v507)[first(&v522) & 7] as u32);
										v808 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v522, a1, v50, v805, v414, 0u32, v806, v807, 0u32, a2);
										v810 = ceq_r(v808, R([vdupq_n_u32(0); 1]));
										v811 = and_r(v522, v810);
										v812 = orr_r(v257, v811);
										v813 = bic_r(v522, v812);
										v814 = any(&v813);
										if v814 {
											'b90: {
												v817 = cne_r(v505, splat(0u32 as u32));
												v818 = v817;
												v819 = and_r(v813, v818);
												v820 = any(&v819);
												if v820 {
													v824 = (words1(add_r(v286, splat(72u32 as u32)))[first(&v819) & 7] as u32);
													v825 = (words1(v252)[first(&v819) & 7] as u32);
													v826 = (words1(v508)[first(&v819) & 7] as u32);
													v827 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v819, a1, v50, v824, v416, 0u32, v825, v826, 0u32, a2);
													v829 = bsl_r(v819, ceq_r(v827, R([vdupq_n_u32(0); 1])), v817);
													v832 = v829;
													break 'b90;
												} else {
													v832 = v817;
													break 'b90;
												}
											}
											v833 = v832;
											v834 = and_r(v813, v833);
											v835 = orr_r(v812, v834);
											(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v835, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
											break 'b52;
										} else {
											(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v812, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
											break 'b52;
										}
									} else {
										(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v257, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
										break 'b52;
									}
								} else {
									(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v257, v253, v254, v255, v256, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
									break 'b52;
								}
							}
						}
						v379 = bic_r(v281, v359);
						v380 = any(&v379);
						if v380 {
							v838 = bsl_r(v379, add_r(v252, splat(1u32 as u32)), v252);
							(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v379, v838, v360, v361, v362, v363, v359, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
							continue 'l12;
						} else {
							v275 = v359;
							break 'b29;
						}
					} else {
						v275 = v257;
						break 'b29;
					}
				} else {
					v275 = v257;
					break 'b29;
				}
			}
			v276 = bic_r(v9, v275);
			v277 = any(&v276);
			if v277 {
				(v843, v844, v845, v846, v847, v848) = (v276, splat(0u32 as u32), splat(v19 as u32), v275, splat(v19 as u32), splat(v19 as u32));
				'l45: loop {
					v849 = any(&v843);
					if v849 {
						v852 = clt_r(v844, splat(v55 as u32));
						v853 = and_r(v843, v852);
						v854 = any(&v853);
						if v854 {
							'b76: {
								v858 = add_r(splat(v151 as u32), mul_r(v844, splat(200u32 as u32)));
								v859 = add_r(v858, splat(8u32 as u32));
								v860 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v860 as u64) as *mut u8, 104);
								v862 = (cx.fp as u64).wrapping_add(57392);
								v863 = (((v862 as u64)) as *const u32).read_unaligned();
								v864 = mul_r(splat(2u32 as u32), v844);
								v868 = bsl_r(v853, add_r(splat(v863 as u32), mul_r(add_r(v864, splat(0u32 as u32)), splat(128u32 as u32))), v845);
								v869 = (cx.fp as u64).wrapping_add(67840);
								v870 = (words1(v868)[first(&v853) & 7] as u32);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v853, v51, v870);
								v872 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v872 as u64) as *const u8, (v869 as u64) as *mut u8, 88);
								v874 = (cx.fp as u64).wrapping_add(59904);
								ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v853, v869, 4294967295u32);
								v876 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v876 as u64) as *const u8, (v874 as u64) as *mut u8, 248);
								v878 = (cx.fp as u64).wrapping_add(57856);
								i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v853, v874);
								v880 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v880 as u64) as *const u8, (v878 as u64) as *mut u8, 64);
								v882 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v878 as u64) as *const u8, (v882 as u64) as *mut u8, 64);
								v884 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v882 as u64) as *const u8, (v884 as u64) as *mut u8, 64);
								v886 = (words1(v859)[first(&v853) & 7] as u32);
								v887 = (words1(v844)[first(&v853) & 7] as u32);
								v888 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v853, a1, v50, v886, v884, 1u32, v887, 0u32, 0u32, a2);
								v890 = ceq_r(v888, R([vdupq_n_u32(0); 1]));
								v891 = and_r(v853, v890);
								v892 = orr_r(v846, v891);
								v893 = bic_r(v853, v892);
								v894 = any(&v893);
								if v894 {
									v897 = add_r(v858, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v860 as u64) as *mut u8, 104);
									v899 = (((v862 as u64)) as *const u32).read_unaligned();
									v903 = bsl_r(v893, add_r(splat(v899 as u32), mul_r(add_r(v864, splat(1u32 as u32)), splat(128u32 as u32))), v847);
									v904 = (words1(v903)[first(&v893) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v893, v51, v904);
									core::ptr::copy((v872 as u64) as *const u8, (v869 as u64) as *mut u8, 88);
									ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v893, v869, 4294967295u32);
									core::ptr::copy((v876 as u64) as *const u8, (v874 as u64) as *mut u8, 248);
									i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v893, v874);
									core::ptr::copy((v880 as u64) as *const u8, (v878 as u64) as *mut u8, 64);
									core::ptr::copy((v878 as u64) as *const u8, (v882 as u64) as *mut u8, 64);
									v912 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v882 as u64) as *const u8, (v912 as u64) as *mut u8, 64);
									v914 = (words1(v897)[first(&v893) & 7] as u32);
									v915 = (words1(v844)[first(&v893) & 7] as u32);
									v916 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v893, a1, v50, v914, v912, 1u32, v915, 1u32, 0u32, a2);
									v918 = ceq_r(v916, R([vdupq_n_u32(0); 1]));
									v919 = and_r(v893, v918);
									v920 = orr_r(v892, v919);
									v921 = bic_r(v893, v920);
									v922 = any(&v921);
									if v922 {
										v931 = add_r(v858, splat(136u32 as u32));
										v933 = add_r(splat(v59.wrapping_add(v65) as u32), v844);
										core::ptr::copy((v50 as u64) as *const u8, (v860 as u64) as *mut u8, 104);
										v935 = (cx.fp as u64).wrapping_add(57384);
										v936 = (((v935 as u64)) as *const u32).read_unaligned();
										v937 = (cx.fp as u64).wrapping_add(57440);
										v938 = (((v937 as u64)) as *const u32).read_unaligned();
										v945 = bsl_r(v921, add_r(splat(v936 as u32), mul_r(add_r(mul_r(add_r(mul_r(v933, splat(v938 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v848);
										v946 = (words1(v945)[first(&v921) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v921, v51, v946);
										core::ptr::copy((v872 as u64) as *const u8, (v869 as u64) as *mut u8, 88);
										ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v921, v869, 4294967295u32);
										core::ptr::copy((v876 as u64) as *const u8, (v874 as u64) as *mut u8, 248);
										i4cda68d3e47a1bb9(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v921, v874);
										core::ptr::copy((v880 as u64) as *const u8, (v878 as u64) as *mut u8, 64);
										core::ptr::copy((v878 as u64) as *const u8, (v882 as u64) as *mut u8, 64);
										v954 = (cx.fp as u64).wrapping_add(17408);
										core::ptr::copy((v882 as u64) as *const u8, (v954 as u64) as *mut u8, 64);
										v956 = (words1(v931)[first(&v921) & 7] as u32);
										v957 = (words1(v933)[first(&v921) & 7] as u32);
										v958 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v921, a1, v50, v956, v954, 0u32, v957, 0u32, 0u32, a2);
										v960 = ceq_r(v958, R([vdupq_n_u32(0); 1]));
										v961 = and_r(v921, v960);
										v962 = orr_r(v920, v961);
										(v925, v926, v927) = (v962, v903, v945);
										break 'b76;
									} else {
										(v925, v926, v927) = (v920, v903, v848);
										break 'b76;
									}
								} else {
									(v925, v926, v927) = (v892, v847, v848);
									break 'b76;
								}
							}
							v928 = bic_r(v853, v925);
							v929 = any(&v928);
							if v929 {
								v966 = bsl_r(v928, add_r(v844, splat(1u32 as u32)), v844);
								(v843, v844, v845, v846, v847, v848) = (v928, v966, v868, v925, v926, v927);
								continue 'l45;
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
	}
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0fe530915cb73a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1024308ecd8d89a(cx: Cx) {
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
	i516b034e165ed85a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie139202d5f2ebbea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v12 = fla((cx.fp as u64).wrapping_add(14080), 208);
		ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, false);
		v14 = fla((cx.fp as u64).wrapping_add(58880), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(58880), &v4, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v4, 208);
		v17 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v23 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(42496), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(42496), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39424), 64);
		cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25088), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(54784), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(54784), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32000), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(54784), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie153189d5c300b0c(cx: Cx) {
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
	i4a80e446cbfdb518(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1dc3c2f69d2760f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v1 = k;
	(v9, v10, v11) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(v10, a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v22 = add_r(splat(48u32 as u32), v10);
					v25 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
					v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
					v31 = bsl_w(v18, orr_r(v11, shlv64(v26, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v10), R([vdupq_n_u32(0); 1]))), splat(63)))), v11);
					if v19 {
						v35 = bsl_r(v18, add_r(v10, splat(1u32 as u32)), v10);
						(v9, v10, v11) = (v18, v35, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie24bd9e22cf657aa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = iedd372769cb4301f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i12e95c3f5d22bc0a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie29e2804bbdc9c8a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v216: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v219: R<2>;
	let mut v221: R<2>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v6, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v6, v99);
		v101 = bic_r(v6, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v114 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v68, v71, true);
				v116 = fla((cx.fp as u64).wrapping_add(108544), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(108544), &v101, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v101, 208);
				v119 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v121);
				v123 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v125 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v122, v124);
				v127 = fla((cx.fp as u64).wrapping_add(92160), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(92160), &v101, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v101, 64);
				v130 = (((v120 as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v130);
				v132 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v134 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v54, v134);
				v136 = fla((cx.fp as u64).wrapping_add(89088), 64);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v138 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v101);
				v141 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i1a00e0ec928fc01a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, splat64(v135 as u64), v113, v140);
				v143 = fla((cx.fp as u64).wrapping_add(114688), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(114688), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(0u64 as u64)), v101);
				v151 = clt_r(v82, v149);
				v152 = and_r(v101, v151);
				v153 = any(&v152);
				if v153 {
					idc3ab1ce9d301a55(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v152, v113, v119, v82);
					if65dd96d0f1bf8c5(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v152, v113, v119, v82);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v160 = fla((cx.fp as u64).wrapping_add(44288), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
				v162 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(104448), &v101, 216);
				v164 = ld_u32(((cx.fp as u64).wrapping_add(44288)) as *const u8, iota(0), 216);
				v165 = fla((cx.fp as u64).wrapping_add(51200), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v113);
				cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(104448), &v101, 216);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(51200).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v170 = add_r(v164, v169);
				cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(4u64 as u64)), v101);
				v177 = clt_r(v82, mul_r(v170, v174));
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(58112), 472);
					i56a7e1ef7afc1c83(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, v113, splat64(v131 as u64));
					v183 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(58112), (cx.fp as u64).wrapping_add(125952), &v178, 472);
					i26ba69080c6ae361(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v178, splat64(v131 as u64), v132, v181, v82);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(20152), 208);
			v189 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 208);
			v190 = i4b5bdd0e41f4cd70(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v101, v189);
			cpyb((cx.fp as u64).wrapping_add(89088), (cx.fp as u64).wrapping_add(33280), &v101, 64);
			v192 = ld_u64(((cx.fp as u64).wrapping_add(89088)) as *const u8, iota(0), 64);
			v194 = lda_u32(add64(v192, splat64(4u64 as u64)), v101);
			v197 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v194, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v199, v200) = (v101, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v201 = any(&v199);
					if v201 {
						v210 = clt_r(v200, v197);
						v211 = and_r(v199, v210);
						v212 = any(&v211);
						if v212 {
							v216 = bsl_r(v211, mul_r(v200, splat(2u32 as u32)), v200);
							(v199, v200) = (v211, v216);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v205 = clt_r(v82, mul_r(v190, v200));
				v206 = and_r(v101, v205);
				v207 = any(&v206);
				if v207 {
					v219 = fla((cx.fp as u64).wrapping_add(73216), 472);
					i56a7e1ef7afc1c83(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v206, v113, splat64(v131 as u64));
					v221 = fla((cx.fp as u64).wrapping_add(125952), 472);
					cpyb((cx.fp as u64).wrapping_add(73216), (cx.fp as u64).wrapping_add(125952), &v206, 472);
					i976a4f09c792bf3a(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v206, v113, splat64(v131 as u64), v219, v82);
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

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a218b98d7c0402(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<1>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words1(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a4140c23dec617(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = ie8df15673566c9b7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `i128_sub`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2c0f36a45c23455(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: i64;
	let mut v11: i64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v23: u32;
	let mut v28: u64;
	'b3: {
		v0 = k;
		v6 = (((a0 as u64)) as *const u64).read_unaligned();
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v12 = (cx.fp as u64).wrapping_add(1024);
		(((v12 as u64)) as *mut u64).write_unaligned(v6.wrapping_sub(v7));
		v15 = (cx.fp as u64).wrapping_add(1032);
		v16 = (v9 as u64);
		v18 = v16.wrapping_sub(((v11 as u64)));
		if ((v6 < v7)) {
			v23 = 1u32;
			break 'b3;
		} else {
			v23 = 0u32;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i64).write_unaligned(((v18.wrapping_sub(((v23 as u64))) as i64)));
	v28 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v12 as u64) as *const u8, (v28 as u64) as *mut u8, 16);
	return ;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ef27fe2e25148e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie319b23ad4b3fa68(cx: Cx) {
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
	i70722dad16087afb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie354262465c08638(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

