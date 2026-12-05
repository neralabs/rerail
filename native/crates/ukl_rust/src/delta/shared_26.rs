//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe fn i624f45bba2af144b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<2>;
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
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v158: bool;
	let mut v273: bool;
	let mut v103: u32;
	let mut v111: u32;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v275: R<2>;
	let mut v168: R<2>;
	let mut v171: R<4>;
	let mut v174: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v286: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v186: bool;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v292: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v304: R<2>;
	let mut v305: u64;
	let mut v306: u32;
	let mut v308: u64;
	let mut v310: R<2>;
	let mut v312: u32;
	let mut v313: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v328: u64;
	let mut v331: R<2>;
	let mut v332: u32;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v338: R<2>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v395: R<2>;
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
	let mut v428: R<2>;
	let mut v429: u64;
	let mut v430: u32;
	let mut v432: u64;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v854: bool;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v213: R<2>;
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
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v341: u32;
	let mut v439: u64;
	let mut v440: i64;
	let mut v441: i64;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v346: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v450: i64;
	let mut v451: u64;
	let mut v452: i64;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v843: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: u64;
	let mut v867: u64;
	let mut v868: u32;
	let mut v869: R<2>;
	let mut v873: R<2>;
	let mut v874: u64;
	let mut v875: u32;
	let mut v877: u64;
	let mut v879: u64;
	let mut v881: u64;
	let mut v883: u64;
	let mut v885: u64;
	let mut v887: u64;
	let mut v889: u64;
	let mut v891: u32;
	let mut v892: u32;
	let mut v893: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: bool;
	let mut v349: u32;
	let mut v350: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v461: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u32;
	let mut v484: R<2>;
	let mut v485: u64;
	let mut v486: u32;
	let mut v487: u32;
	let mut v489: R<4>;
	let mut v491: u64;
	let mut v493: u64;
	let mut v495: u64;
	let mut v497: u64;
	let mut v499: u64;
	let mut v501: u32;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v902: R<2>;
	let mut v904: u32;
	let mut v908: R<2>;
	let mut v909: u32;
	let mut v917: u64;
	let mut v919: u32;
	let mut v920: u32;
	let mut v921: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v525: R<4>;
	let mut v535: R<4>;
	let mut v527: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v530: u64;
	let mut v533: R<4>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v936: R<2>;
	let mut v938: R<2>;
	let mut v940: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v943: u32;
	let mut v950: R<2>;
	let mut v951: u32;
	let mut v959: u64;
	let mut v961: u32;
	let mut v962: u32;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v801: R<2>;
	let mut v805: R<2>;
	let mut v810: u32;
	let mut v811: u32;
	let mut v812: u32;
	let mut v813: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v971: R<2>;
	let mut v543: u32;
	let mut v544: bool;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<4>;
	let mut v554: R<4>;
	let mut v555: R<4>;
	let mut v556: R<2>;
	let mut v829: u32;
	let mut v830: u32;
	let mut v831: u32;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v557: bool;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<4>;
	let mut v562: R<4>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v588: R<4>;
	let mut v590: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v593: R<2>;
	let mut v594: R<4>;
	let mut v595: R<4>;
	let mut v596: R<4>;
	let mut v597: R<2>;
	let mut v681: u32;
	let mut v682: u32;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v607: bool;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v707: u64;
	let mut v710: R<4>;
	let mut v711: R<2>;
	let mut v713: u32;
	let mut v714: u32;
	let mut v721: R<2>;
	let mut v722: u32;
	let mut v730: u64;
	let mut v733: u64;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<4>;
	let mut v738: bool;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v609: R<4>;
	let mut v610: R<2>;
	let mut v611: R<4>;
	let mut v612: R<4>;
	let mut v677: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: u32;
	let mut v745: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v761: u64;
	let mut v763: R<4>;
	let mut v766: R<4>;
	let mut v767: R<2>;
	let mut v628: u32;
	let mut v629: u32;
	let mut v636: R<2>;
	let mut v637: u64;
	let mut v638: u32;
	let mut v639: u32;
	let mut v640: u32;
	let mut v643: u64;
	let mut v646: u64;
	let mut v650: u32;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<4>;
	let mut v617: R<2>;
	let mut v770: bool;
	let mut v771: u64;
	let mut v772: u64;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v654: R<4>;
	let mut v664: R<4>;
	let mut v656: u64;
	let mut v657: u64;
	let mut v658: u64;
	let mut v659: u64;
	let mut v662: R<4>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v665: R<4>;
	let mut v668: R<4>;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v673: R<2>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 2]);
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
							i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64).wrapping_add(62464);
							core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
							v91 = (cx.fp as u64).wrapping_add(57344);
							core::ptr::copy((v50 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
							v93 = (cx.fp as u64).wrapping_add(57392);
							v94 = (((v93 as u64)) as *const u32).read_unaligned();
							if3f752a30d97f6f0(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32)));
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
					v171 = cat_w(and_r(v168, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v162, v168), 1);
					v179 = bsl_r(v162, (lo::<2, 4>(add64(v171, mul64(sx64(v174), splat64((8i64 as i64) as u64))))), v155);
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
									v215 = (words2(v213)[first(&v195) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v51, v215);
									v217 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v217 as u64) as *const u8, (v214 as u64) as *mut u8, 88);
									v219 = (cx.fp as u64).wrapping_add(59904);
									i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v214, 4294967295u32);
									v221 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 248);
									v223 = (cx.fp as u64).wrapping_add(57856);
									i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v219);
									v225 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v225 as u64) as *const u8, (v223 as u64) as *mut u8, 64);
									v227 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v223 as u64) as *const u8, (v227 as u64) as *mut u8, 64);
									v229 = (cx.fp as u64).wrapping_add(13312);
									core::ptr::copy((v227 as u64) as *const u8, (v229 as u64) as *mut u8, 64);
									v231 = (words2(v200)[first(&v195) & 7] as u32);
									v232 = (words2(v154)[first(&v195) & 7] as u32);
									v233 = (words2(v183)[first(&v195) & 7] as u32);
									v234 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v195, a1, v50, v231, v229, 0u32, v232, 0u32, v233, a2);
									v236 = ceq_r(v234, R([vdupq_n_u32(0); 2]));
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
									v306 = (words2(v304)[first(&v281) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v51, v306);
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
									v326 = (words2(v324)[first(&v281) & 7] as u32);
									ia6e47ed9ba14fa46(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v305, v326);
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
								v349 = (words2(v331)[first(&v281) & 7] as u32);
								v350 = (words2(v340)[first(&v281) & 7] as u32);
								v351 = (words2(v252)[first(&v281) & 7] as u32);
								v352 = (words2(v348)[first(&v281) & 7] as u32);
								v353 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, a1, v50, v349, v291, v350, v351, v352, 0u32, a2);
								v355 = ceq_r(v353, R([vdupq_n_u32(0); 2]));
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
										v397 = (words2(v395)[first(&v281) & 7] as u32);
										i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v51, v397);
										v399 = (cx.fp as u64).wrapping_add(76288);
										core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
										v401 = (cx.fp as u64).wrapping_add(59904);
										i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v396, 4294967295u32);
										v403 = (cx.fp as u64).wrapping_add(88064);
										core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
										v405 = (cx.fp as u64).wrapping_add(57856);
										i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v401);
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
										v430 = (words2(v428)[first(&v281) & 7] as u32);
										i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v51, v430);
										v432 = (cx.fp as u64).wrapping_add(60928);
										core::ptr::copy((v432 as u64) as *const u8, (v429 as u64) as *mut u8, 88);
										core::ptr::copy((v429 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
										v435 = i6940116a4d157558(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, splat64(v49 as u64), splat(v59 as u32), v252);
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
												v486 = (words2(v252)[first(&v458) & 7] as u32);
												v487 = (words2(v484)[first(&v458) & 7] as u32);
												iacf055d86f066876(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, a0, v486, 0u32, v63, v487);
												v489 = fla((cx.fp as u64).wrapping_add(80384), 88);
												{ let f = at((cx.fp as u64).wrapping_add(80384), iota(0), 88); core::ptr::copy(f[first(&v458) & 7] as *const u8, (v485 as u64) as *mut u8, 88); }
												v491 = (cx.fp as u64).wrapping_add(32256);
												i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, v485, 4294967295u32);
												v493 = (cx.fp as u64).wrapping_add(72704);
												core::ptr::copy((v493 as u64) as *const u8, (v491 as u64) as *mut u8, 248);
												v495 = (cx.fp as u64).wrapping_add(30208);
												i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, v491);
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
													v543 = (words2(v252)[first(&v540) & 7] as u32);
													v544 = ifcad3ea2a7962933(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v540, a0, v543, v63);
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
																	v588 = mul64(cat_w(v551, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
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
																						v638 = (words2(v252)[first(&v623) & 7] as u32);
																						v639 = (words2(v602)[first(&v623) & 7] as u32);
																						v640 = (words2(v636)[first(&v623) & 7] as u32);
																						iacf055d86f066876(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, a0, v638, v639, v63, v640);
																						{ let f = at((cx.fp as u64).wrapping_add(80384), iota(0), 88); core::ptr::copy(f[first(&v623) & 7] as *const u8, (v637 as u64) as *mut u8, 88); }
																						v643 = (cx.fp as u64).wrapping_add(46080);
																						i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, v637, 4294967295u32);
																						core::ptr::copy((v493 as u64) as *const u8, (v643 as u64) as *mut u8, 248);
																						v646 = (cx.fp as u64).wrapping_add(44032);
																						i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, v643);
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
													v702 = and_r(v695, ceq_r(and_r(and_r(v696, cne_r(v435, splat(2u32 as u32))), v694), R([vdupq_n_u32(0); 2])));
													v703 = and_r(v563, v702);
													v704 = any(&v703);
													if v704 {
														'b113: {
															v707 = (cx.fp as u64).wrapping_add(43520);
															v710 = add64(splat64(v461 as u64), mul64(cat_w(v559, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v711 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v703, v559), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
															v713 = (((v385 as u64)) as *const u32).read_unaligned();
															v714 = (((v387 as u64)) as *const u32).read_unaligned();
															v721 = bsl_r(v703, add_r(splat(v713 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v714 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v711), splat(128u32 as u32))), v267);
															v722 = (words2(v721)[first(&v703) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v51, v722);
															core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
															i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v396, 4294967295u32);
															core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
															i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v401);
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
																v753 = (words2(v752)[first(&v736) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v51, v753);
																core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
																i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v396, 4294967295u32);
																core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
																i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v401);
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
														v770 = (words2(cne_r(v559, splat(1u32 as u32)))[first(&v703) & 7] != 0);
														v771 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, v707, v733, v770);
														v772 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, v382, v382, false);
														v774 = splat(if ((v771 < v772)) { u32::MAX } else { 0 });
														v775 = and_r(v703, v774);
														v776 = any(&v775);
														if v776 {
															core::ptr::copy((v707 as u64) as *const u8, (v414 as u64) as *mut u8, 64);
															core::ptr::copy((v733 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
															v780 = and_r(v775, v734);
															v781 = bic_r(v775, v734);
															v783 = bsl_r(v781, splat(18u32 as u32), bsl_r(v780, splat(0u32 as u32), v270));
															v784 = bsl_r(v775, v783, splat(0u32 as u32));
															v786 = ceq_r(v559, splat(0u32 as u32));
															v787 = and_r(v775, v786);
															v788 = bic_r(v775, v786);
															v790 = bsl_r(v788, splat(1u32 as u32), bsl_r(v787, splat(0u32 as u32), v271));
															v791 = bsl_r(v775, v790, splat(0u32 as u32));
															v792 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v775, v559), 4);
															v793 = bsl_r(v775, v792, splat(0u32 as u32));
															v794 = bsl_r(v780, splat(0u32 as u32), v272);
															v795 = ld_u32(base_on(&v781, 0u64.wrapping_add((v461 as u64))), ix_on(v781, v559), 4);
															v797 = bsl_r(v781, add_r(v795, splat(1u32 as u32)), v794);
															v798 = bsl_r(v775, v797, splat(0u32 as u32));
															(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (v784, v791, v793, v798, v484, v535, v536, v560, v561, v562, v689, v721, v766, v767, v783, v790, v797);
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
										v801 = add_r(v286, splat(0u32 as u32));
										{ let i = words2(v801); stj_u32(v522, v505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v805 = add_r(v286, splat(4u32 as u32));
										{ let i = words2(v805); stj_u32(v522, v506, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v810 = (words2(add_r(v286, splat(8u32 as u32)))[first(&v522) & 7] as u32);
										v811 = (words2(v252)[first(&v522) & 7] as u32);
										v812 = (words2(v507)[first(&v522) & 7] as u32);
										v813 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v522, a1, v50, v810, v414, 0u32, v811, v812, 0u32, a2);
										v815 = ceq_r(v813, R([vdupq_n_u32(0); 2]));
										v816 = and_r(v522, v815);
										v817 = orr_r(v257, v816);
										v818 = bic_r(v522, v817);
										v819 = any(&v818);
										if v819 {
											'b90: {
												v822 = cne_r(v505, splat(0u32 as u32));
												v823 = v822;
												v824 = and_r(v818, v823);
												v825 = any(&v824);
												if v825 {
													v829 = (words2(add_r(v286, splat(72u32 as u32)))[first(&v824) & 7] as u32);
													v830 = (words2(v252)[first(&v824) & 7] as u32);
													v831 = (words2(v508)[first(&v824) & 7] as u32);
													v832 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v824, a1, v50, v829, v416, 0u32, v830, v831, 0u32, a2);
													v834 = bsl_r(v824, ceq_r(v832, R([vdupq_n_u32(0); 2])), v822);
													v837 = v834;
													break 'b90;
												} else {
													v837 = v822;
													break 'b90;
												}
											}
											v838 = v837;
											v839 = and_r(v818, v838);
											v840 = orr_r(v817, v839);
											(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v840, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
											break 'b52;
										} else {
											(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v817, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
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
							v843 = bsl_r(v379, add_r(v252, splat(1u32 as u32)), v252);
							(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v379, v843, v360, v361, v362, v363, v359, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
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
				(v848, v849, v850, v851, v852, v853) = (v276, splat(0u32 as u32), splat(v19 as u32), v275, splat(v19 as u32), splat(v19 as u32));
				'l45: loop {
					v854 = any(&v848);
					if v854 {
						v857 = clt_r(v849, splat(v55 as u32));
						v858 = and_r(v848, v857);
						v859 = any(&v858);
						if v859 {
							'b76: {
								v863 = add_r(splat(v151 as u32), mul_r(v849, splat(200u32 as u32)));
								v864 = add_r(v863, splat(8u32 as u32));
								v865 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v865 as u64) as *mut u8, 104);
								v867 = (cx.fp as u64).wrapping_add(57392);
								v868 = (((v867 as u64)) as *const u32).read_unaligned();
								v869 = mul_r(splat(2u32 as u32), v849);
								v873 = bsl_r(v858, add_r(splat(v868 as u32), mul_r(add_r(v869, splat(0u32 as u32)), splat(128u32 as u32))), v850);
								v874 = (cx.fp as u64).wrapping_add(67840);
								v875 = (words2(v873)[first(&v858) & 7] as u32);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v858, v51, v875);
								v877 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v877 as u64) as *const u8, (v874 as u64) as *mut u8, 88);
								v879 = (cx.fp as u64).wrapping_add(59904);
								i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v858, v874, 4294967295u32);
								v881 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v881 as u64) as *const u8, (v879 as u64) as *mut u8, 248);
								v883 = (cx.fp as u64).wrapping_add(57856);
								i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v858, v879);
								v885 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v885 as u64) as *const u8, (v883 as u64) as *mut u8, 64);
								v887 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v883 as u64) as *const u8, (v887 as u64) as *mut u8, 64);
								v889 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v887 as u64) as *const u8, (v889 as u64) as *mut u8, 64);
								v891 = (words2(v864)[first(&v858) & 7] as u32);
								v892 = (words2(v849)[first(&v858) & 7] as u32);
								v893 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v858, a1, v50, v891, v889, 1u32, v892, 0u32, 0u32, a2);
								v895 = ceq_r(v893, R([vdupq_n_u32(0); 2]));
								v896 = and_r(v858, v895);
								v897 = orr_r(v851, v896);
								v898 = bic_r(v858, v897);
								v899 = any(&v898);
								if v899 {
									v902 = add_r(v863, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v865 as u64) as *mut u8, 104);
									v904 = (((v867 as u64)) as *const u32).read_unaligned();
									v908 = bsl_r(v898, add_r(splat(v904 as u32), mul_r(add_r(v869, splat(1u32 as u32)), splat(128u32 as u32))), v852);
									v909 = (words2(v908)[first(&v898) & 7] as u32);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v898, v51, v909);
									core::ptr::copy((v877 as u64) as *const u8, (v874 as u64) as *mut u8, 88);
									i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v898, v874, 4294967295u32);
									core::ptr::copy((v881 as u64) as *const u8, (v879 as u64) as *mut u8, 248);
									i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v898, v879);
									core::ptr::copy((v885 as u64) as *const u8, (v883 as u64) as *mut u8, 64);
									core::ptr::copy((v883 as u64) as *const u8, (v887 as u64) as *mut u8, 64);
									v917 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v887 as u64) as *const u8, (v917 as u64) as *mut u8, 64);
									v919 = (words2(v902)[first(&v898) & 7] as u32);
									v920 = (words2(v849)[first(&v898) & 7] as u32);
									v921 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v898, a1, v50, v919, v917, 1u32, v920, 1u32, 0u32, a2);
									v923 = ceq_r(v921, R([vdupq_n_u32(0); 2]));
									v924 = and_r(v898, v923);
									v925 = orr_r(v897, v924);
									v926 = bic_r(v898, v925);
									v927 = any(&v926);
									if v927 {
										v936 = add_r(v863, splat(136u32 as u32));
										v938 = add_r(splat(v59.wrapping_add(v65) as u32), v849);
										core::ptr::copy((v50 as u64) as *const u8, (v865 as u64) as *mut u8, 104);
										v940 = (cx.fp as u64).wrapping_add(57384);
										v941 = (((v940 as u64)) as *const u32).read_unaligned();
										v942 = (cx.fp as u64).wrapping_add(57440);
										v943 = (((v942 as u64)) as *const u32).read_unaligned();
										v950 = bsl_r(v926, add_r(splat(v941 as u32), mul_r(add_r(mul_r(add_r(mul_r(v938, splat(v943 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v853);
										v951 = (words2(v950)[first(&v926) & 7] as u32);
										i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v926, v51, v951);
										core::ptr::copy((v877 as u64) as *const u8, (v874 as u64) as *mut u8, 88);
										i25199d2c72e20229(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v926, v874, 4294967295u32);
										core::ptr::copy((v881 as u64) as *const u8, (v879 as u64) as *mut u8, 248);
										i232e47576ad76c5c(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v926, v879);
										core::ptr::copy((v885 as u64) as *const u8, (v883 as u64) as *mut u8, 64);
										core::ptr::copy((v883 as u64) as *const u8, (v887 as u64) as *mut u8, 64);
										v959 = (cx.fp as u64).wrapping_add(17408);
										core::ptr::copy((v887 as u64) as *const u8, (v959 as u64) as *mut u8, 64);
										v961 = (words2(v936)[first(&v926) & 7] as u32);
										v962 = (words2(v938)[first(&v926) & 7] as u32);
										v963 = ice0c4f391abb95ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v926, a1, v50, v961, v959, 0u32, v962, 0u32, 0u32, a2);
										v965 = ceq_r(v963, R([vdupq_n_u32(0); 2]));
										v966 = and_r(v926, v965);
										v967 = orr_r(v925, v966);
										(v930, v931, v932) = (v967, v908, v950);
										break 'b76;
									} else {
										(v930, v931, v932) = (v925, v908, v853);
										break 'b76;
									}
								} else {
									(v930, v931, v932) = (v897, v852, v853);
									break 'b76;
								}
							}
							v933 = bic_r(v858, v930);
							v934 = any(&v933);
							if v934 {
								v971 = bsl_r(v933, add_r(v849, splat(1u32 as u32)), v849);
								(v848, v849, v850, v851, v852, v853) = (v933, v971, v873, v930, v931, v932);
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

/// `order_open_items`'s chunk of every lane.
pub(super) unsafe fn i62811b61715751a8(cx: Cx) {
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
	ia84ba75095a50c74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_claim`'s chunk of every lane.
pub(super) unsafe fn i629fd8a4614694fa(cx: Cx) {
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
	i954cc0e0d0ce761b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_size`'s chunk of every lane.
pub(super) unsafe fn i62a0dd0caa6f0b29(cx: Cx) {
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
	iade868558ce3ef4c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ic_run_start`, called.
pub(super) unsafe fn i62adf992a8539d31(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `clif_f16_columns`, called.
#[inline]
pub(super) unsafe fn i62aec9a94da93022(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn i62e2d0190a381e92(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = if8131b52555c6f5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_open`, called.
pub(super) unsafe fn i630eed90e5b4ece5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v191: R<4>;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v78: R<2>;
	let mut v90: bool;
	let mut v233: R<2>;
	let mut v245: bool;
	let mut v85: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v240: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v107: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v253: R<2>;
	let mut v265: bool;
	let mut v114: R<2>;
	let mut v121: bool;
	let mut v260: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v275: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v282: R<2>;
	let mut v287: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v152: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v182: R<2>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v304: R<4>;
	let mut v306: u64;
	let mut v307: R<4>;
	let mut v311: u8;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v178: R<2>;
	let mut v320: u32;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v332: R<2>;
	let mut v340: R<2>;
	let mut v360: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words2(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words2(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words2(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words2(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words2(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													}
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words2(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words2(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla((cx.fp as u64).wrapping_add(8192), 216);
			i1a42f256945a62e0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = (cx.fp as u64).wrapping_add(32768);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 216), [(v193 as u64); 8], &v47, 216);
			v196 = ld_u32(((cx.fp as u64).wrapping_add(8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words2(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words2(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words2(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words2(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words2(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words2(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
											v353 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words2(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words2(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

/// `consolidate_open_inner`, called.
pub(super) unsafe fn i631a4ad693b115d6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v118: R<2>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v151: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: bool;
	let mut v188: R<2>;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v210: R<2>;
	let mut v206: u32;
	let mut v208: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<4>;
	let mut v218: R<4>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(93184);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			'b16: {
				v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
				v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
				i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v66, v69, true);
				v124 = fla((cx.fp as u64).wrapping_add(95744), 208);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(95744), &v7, 208);
				cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
				v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
				v128 = v66.wrapping_add(4u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v129);
				v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
				v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
				v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v130, v132);
				v135 = fla((cx.fp as u64).wrapping_add(79360), 64);
				cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(79360), &v7, 64);
				cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
				v138 = (((v128 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v52, v138);
				ia32259ba2e223461(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v7, v127, a30, a31, a27);
				v141 = cne_r(a30, splat(0u32 as u32));
				v142 = v141;
				v143 = bic_r(v7, v142);
				v144 = any(&v143);
				if v144 {
					v146 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v143, 64);
					v148 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v149 = (((cx.fp as u64).wrapping_add(76288).wrapping_add(first(&v143) as u64 * 64)) as *const u64).read_unaligned();
					v151 = (((v149.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = bsl_r(v143, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), v141);
					v156 = v153;
					break 'b16;
				} else {
					v156 = v141;
					break 'b16;
				}
			}
			v157 = v156;
			v158 = and_r(v7, v157);
			v159 = bic_r(v7, v158);
			v160 = any(&v159);
			if v160 {
				'b21: {
					v162 = fla((cx.fp as u64).wrapping_add(38656), 104);
					v164 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v52, v164);
					v166 = fla((cx.fp as u64).wrapping_add(76288), 64);
					cpyb((cx.fp as u64).wrapping_add(76288), (cx.fp as u64).wrapping_add(34304), &v159, 64);
					v168 = ld_u64(((cx.fp as u64).wrapping_add(76288)) as *const u8, iota(0), 64);
					v170 = lda_u32(add64(v168, splat64(4u64 as u64)), v159);
					v171 = fla((cx.fp as u64).wrapping_add(41984), 104);
					ida86d00ae91b14a1(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, splat64(v165 as u64), v121, v170);
					v173 = fla((cx.fp as u64).wrapping_add(101888), 104);
					cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(101888), &v159, 104);
					cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v159, 104);
					i1838fa1e79577bc2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v159, v121, v127, v139, v162, 3u32, v77);
					v177 = v77.wrapping_add(360u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = (v178 != 0u32);
					if v179 {
						v188 = splat(if v179 { u32::MAX } else { 0 });
						break 'b21;
					} else {
						v184 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v186 = bsl_r(v159, splat(if ((v184 != 0u32)) { u32::MAX } else { 0 }), splat(if v179 { u32::MAX } else { 0 }));
						v188 = v186;
						break 'b21;
					}
				}
				'b24: {
					v190 = ceq_r(v188, R([vdupq_n_u32(0); 2]));
					v191 = and_r(v159, v190);
					v192 = any(&v191);
					if v192 {
						v194 = fla((cx.fp as u64).wrapping_add(45312), 472);
						ie9f3a09ff38754a3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v191, v121, splat64(v139 as u64));
						v196 = fla((cx.fp as u64).wrapping_add(113152), 472);
						cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(113152), &v191, 472);
						i14092ef9f064dc99(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v191, v139, v194, v77);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v201 = (((v177 as u64)) as *const u32).read_unaligned();
					v202 = (v201 != 0u32);
					if v202 {
						v210 = splat(if v202 { u32::MAX } else { 0 });
						break 'b27;
					} else {
						v206 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v208 = bsl_r(v159, splat(if ((v206 != 0u32)) { u32::MAX } else { 0 }), splat(if v202 { u32::MAX } else { 0 }));
						v210 = v208;
						break 'b27;
					}
				}
				v212 = ceq_r(v210, R([vdupq_n_u32(0); 2]));
				v213 = and_r(v159, v212);
				v214 = any(&v213);
				if v214 {
					v216 = fla((cx.fp as u64).wrapping_add(60416), 472);
					ie9f3a09ff38754a3(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v213, v121, splat64(v139 as u64));
					v218 = fla((cx.fp as u64).wrapping_add(113152), 472);
					cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(113152), &v213, 472);
					i364ba639dee6b096(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v213, v121, v139, v216, v77);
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

/// `rel_claim_rows`, called.
pub(super) unsafe fn i632c6b10c470f465(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v157: R<2>;
	let mut v188: R<2>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 2]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<2, 4>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v70, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 2]));
				v75 = shlv64(v73, and_r(lo::<2, 4>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 2]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v57);
					v99 = lo::<2, 4>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(v47, mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								{ let i = words2(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 2])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v165, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 2]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words2(v162); stj_u32(v112, (lo::<2, 4>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v191 = add_r(v28, splat(0u32 as u32));
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 2])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words2(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `probe_cmp_at`, called.
pub(super) unsafe fn i633f1409fbe711e7(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i27ba1b3dce016723(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

