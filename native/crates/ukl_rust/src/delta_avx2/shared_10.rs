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
pub(super) unsafe fn i2256638650bd0fbf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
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
	let mut v328: R<2>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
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
	let mut v407: R<2>;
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
	let mut v854: bool;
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
	let mut v225: R<2>;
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
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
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
	let mut v843: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: u64;
	let mut v867: u64;
	let mut v868: u32;
	let mut v869: R<1>;
	let mut v873: R<1>;
	let mut v874: u64;
	let mut v875: u32;
	let mut v877: u64;
	let mut v879: u64;
	let mut v881: u64;
	let mut v883: u64;
	let mut v885: R<2>;
	let mut v887: u64;
	let mut v889: u64;
	let mut v891: u32;
	let mut v892: u32;
	let mut v893: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: bool;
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
	let mut v497: R<2>;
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
	let mut v902: R<1>;
	let mut v904: u32;
	let mut v908: R<1>;
	let mut v909: u32;
	let mut v917: u64;
	let mut v919: u32;
	let mut v920: u32;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v525: R<2>;
	let mut v535: R<2>;
	let mut v527: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v530: u64;
	let mut v533: R<2>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v936: R<1>;
	let mut v938: R<1>;
	let mut v940: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v943: u32;
	let mut v950: R<1>;
	let mut v951: u32;
	let mut v959: u64;
	let mut v961: u32;
	let mut v962: u32;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v801: R<1>;
	let mut v805: R<1>;
	let mut v810: u32;
	let mut v811: u32;
	let mut v812: u32;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v971: R<1>;
	let mut v543: u32;
	let mut v544: bool;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v829: u32;
	let mut v830: u32;
	let mut v831: u32;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v557: bool;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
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
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v654: R<2>;
	let mut v664: R<2>;
	let mut v656: u64;
	let mut v657: u64;
	let mut v658: u64;
	let mut v659: u64;
	let mut v662: R<2>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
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
							ib750ed8166f29f47(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32)));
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
									i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, splat64(v219 as u64));
									v225 = fla((cx.fp as u64).wrapping_add(85504), 64);
									{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v195) & 7] as *const u8, (v223 as u64) as *mut u8, 64); }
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
									i0fe7c554da20669d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v305, v326);
									v328 = fla((cx.fp as u64).wrapping_add(80896), 64);
									{ let f = at((cx.fp as u64).wrapping_add(80896), iota(0), 64); core::ptr::copy(f[first(&v281) & 7] as *const u8, (v325 as u64) as *mut u8, 64); }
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
										i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, splat64(v401 as u64));
										v407 = fla((cx.fp as u64).wrapping_add(85504), 64);
										{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v281) & 7] as *const u8, (v405 as u64) as *mut u8, 64); }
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
										v435 = ie38fd69864ddb078(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v49, v59, v252);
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
												i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, splat64(v491 as u64));
												v497 = fla((cx.fp as u64).wrapping_add(70144), 64);
												{ let f = at((cx.fp as u64).wrapping_add(70144), iota(0), 64); core::ptr::copy(f[first(&v458) & 7] as *const u8, (v495 as u64) as *mut u8, 64); }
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
																						i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, splat64(v643 as u64));
																						{ let f = at((cx.fp as u64).wrapping_add(70144), iota(0), 64); core::ptr::copy(f[first(&v623) & 7] as *const u8, (v646 as u64) as *mut u8, 64); }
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
															i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, splat64(v401 as u64));
															{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v703) & 7] as *const u8, (v405 as u64) as *mut u8, 64); }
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
																i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, splat64(v401 as u64));
																{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v736) & 7] as *const u8, (v405 as u64) as *mut u8, 64); }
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
														v771 = i2ad7ba4de57127fe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, splat64(v707 as u64), splat64(v733 as u64), v770);
														v772 = i2ad7ba4de57127fe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, splat64(v382 as u64), splat64(v382 as u64), false);
														v774 = lt64(v771, v772);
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
										{ let i = words1(v801); stj_u32(v522, v505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v805 = add_r(v286, splat(4u32 as u32));
										{ let i = words1(v805); stj_u32(v522, v506, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v810 = (words1(add_r(v286, splat(8u32 as u32)))[first(&v522) & 7] as u32);
										v811 = (words1(v252)[first(&v522) & 7] as u32);
										v812 = (words1(v507)[first(&v522) & 7] as u32);
										v813 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v522, a1, v50, v810, v414, 0u32, v811, v812, 0u32, a2);
										v815 = ceq_r(v813, R([vdupq_n_u32(0); 1]));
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
													v829 = (words1(add_r(v286, splat(72u32 as u32)))[first(&v824) & 7] as u32);
													v830 = (words1(v252)[first(&v824) & 7] as u32);
													v831 = (words1(v508)[first(&v824) & 7] as u32);
													v832 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v824, a1, v50, v829, v416, 0u32, v830, v831, 0u32, a2);
													v834 = bsl_r(v824, ceq_r(v832, R([vdupq_n_u32(0); 1])), v822);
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
								v875 = (words1(v873)[first(&v858) & 7] as u32);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v858, v51, v875);
								v877 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v877 as u64) as *const u8, (v874 as u64) as *mut u8, 88);
								v879 = (cx.fp as u64).wrapping_add(59904);
								ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v858, v874, 4294967295u32);
								v881 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v881 as u64) as *const u8, (v879 as u64) as *mut u8, 248);
								v883 = (cx.fp as u64).wrapping_add(57856);
								i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v858, splat64(v879 as u64));
								v885 = fla((cx.fp as u64).wrapping_add(85504), 64);
								{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v858) & 7] as *const u8, (v883 as u64) as *mut u8, 64); }
								v887 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v883 as u64) as *const u8, (v887 as u64) as *mut u8, 64);
								v889 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v887 as u64) as *const u8, (v889 as u64) as *mut u8, 64);
								v891 = (words1(v864)[first(&v858) & 7] as u32);
								v892 = (words1(v849)[first(&v858) & 7] as u32);
								v893 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v858, a1, v50, v891, v889, 1u32, v892, 0u32, 0u32, a2);
								v895 = ceq_r(v893, R([vdupq_n_u32(0); 1]));
								v896 = and_r(v858, v895);
								v897 = orr_r(v851, v896);
								v898 = bic_r(v858, v897);
								v899 = any(&v898);
								if v899 {
									v902 = add_r(v863, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v865 as u64) as *mut u8, 104);
									v904 = (((v867 as u64)) as *const u32).read_unaligned();
									v908 = bsl_r(v898, add_r(splat(v904 as u32), mul_r(add_r(v869, splat(1u32 as u32)), splat(128u32 as u32))), v852);
									v909 = (words1(v908)[first(&v898) & 7] as u32);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v898, v51, v909);
									core::ptr::copy((v877 as u64) as *const u8, (v874 as u64) as *mut u8, 88);
									ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v898, v874, 4294967295u32);
									core::ptr::copy((v881 as u64) as *const u8, (v879 as u64) as *mut u8, 248);
									i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v898, splat64(v879 as u64));
									{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v898) & 7] as *const u8, (v883 as u64) as *mut u8, 64); }
									core::ptr::copy((v883 as u64) as *const u8, (v887 as u64) as *mut u8, 64);
									v917 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v887 as u64) as *const u8, (v917 as u64) as *mut u8, 64);
									v919 = (words1(v902)[first(&v898) & 7] as u32);
									v920 = (words1(v849)[first(&v898) & 7] as u32);
									v921 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v898, a1, v50, v919, v917, 1u32, v920, 1u32, 0u32, a2);
									v923 = ceq_r(v921, R([vdupq_n_u32(0); 1]));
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
										v951 = (words1(v950)[first(&v926) & 7] as u32);
										i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v926, v51, v951);
										core::ptr::copy((v877 as u64) as *const u8, (v874 as u64) as *mut u8, 88);
										ic1d7719342665036(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v926, v874, 4294967295u32);
										core::ptr::copy((v881 as u64) as *const u8, (v879 as u64) as *mut u8, 248);
										i53760e78f89e7e4a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v926, splat64(v879 as u64));
										{ let f = at((cx.fp as u64).wrapping_add(85504), iota(0), 64); core::ptr::copy(f[first(&v926) & 7] as *const u8, (v883 as u64) as *mut u8, 64); }
										core::ptr::copy((v883 as u64) as *const u8, (v887 as u64) as *mut u8, 64);
										v959 = (cx.fp as u64).wrapping_add(17408);
										core::ptr::copy((v887 as u64) as *const u8, (v959 as u64) as *mut u8, 64);
										v961 = (words1(v936)[first(&v926) & 7] as u32);
										v962 = (words1(v938)[first(&v926) & 7] as u32);
										v963 = i19a03591de349840(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v926, a1, v50, v961, v959, 0u32, v962, 0u32, 0u32, a2);
										v965 = ceq_r(v963, R([vdupq_n_u32(0); 1]));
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

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2266fd8e01d7bef2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v142 = i6de790878a515713(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `order_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22761170f2eb8cad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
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
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v114 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i1fb2feaaca2a9854(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla((cx.fp as u64).wrapping_add(49152), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(49152), &v101, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla((cx.fp as u64).wrapping_add(20100), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
			v124 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i9cf63458c37a4e4f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 1])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 1]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					i067cb8a66e2af9ab(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla((cx.fp as u64).wrapping_add(29440), 144);
					i1fb2feaaca2a9854(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(49152), &v136, 144);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(29440), &v136, 144);
					v145 = fla((cx.fp as u64).wrapping_add(20084), 144);
					v146 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = fla((cx.fp as u64).wrapping_add(20072), 144);
					v150 = ld_u32(((cx.fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
					{ let i = words1(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = fla((cx.fp as u64).wrapping_add(20064), 144);
					v157 = ld_u32(((cx.fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
					{ let i = words1(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words1(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
										continue 'l15;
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
				}
				v177 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
				v181 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				{ let i = words1(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
				v187 = fla((cx.fp as u64).wrapping_add(20080), 144);
				v188 = ld_u32(((cx.fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
				{ let i = words1(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla((cx.fp as u64).wrapping_add(20096), 144);
				v191 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
				{ let i = words1(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words1(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i227da738488c83bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v157: R<1>;
	let mut v188: R<1>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 1]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<1, 2>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 1])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v70, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 1]));
				v75 = shlv64(v73, and_r(lo::<1, 2>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 1]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v57);
					v99 = lo::<1, 2>(v98);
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
										v134 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 1])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v165, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 1]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words1(v162); stj_u32(v112, (lo::<1, 2>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words1(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `phase_segments`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22c1a9fd44fa8c8d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v137: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v29);
			v45 = i7bec96cad54cae29(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(204u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v94);
									v115 = i7bec96cad54cae29(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v100);
						v129 = icbceb07cba572c05(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v137 = bsl_r(v132, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v132, v137, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v140 = lda_u64(a1, v81);
					{ let a = l64(add64(v140, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v145 = lda_u64(a1, v66);
			v147 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v151 = add64(v145, cat_w(add_r(v147, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
			v152 = v77;
			v153 = bic_r(v66, v152);
			v154 = v78;
			v155 = bic_r(v153, v154);
			sta_u32(v151, v66, bsl_r(v153, bsl_r(v155, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i22d6af6622e0b950(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words1(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		{ let i = words1(v29); stj_u32(v0, (lo::<1, 2>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23898f968db98891(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2389bf7867e80448(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v46: R<1>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 1]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 1]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i276d68b534486f17(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23958d70cc622e2f(cx: Cx) {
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
	ib5412f402954d1f7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23b368b24d0ff073(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = (l64(a3)[first(&v3) & 7] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i766f743a5479fe5f(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
			v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = add64(a3, splat64(60u64 as u64));
					v34 = lda_u32(v33, v26);
					v36 = ceq_r(v34, splat(4294967295u32 as u32));
					v37 = bic_r(v26, v36);
					v38 = any(&v37);
					if v38 {
						v41 = lda_u32(v33, v37);
						v42 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, a3, a4, v41);
						v43 = bsl_w(v37, v42, splat64((0i64 as i64) as u64));
						v46 = v43;
						break 'b8;
					} else {
						v46 = splat64((0i64 as i64) as u64);
						break 'b8;
					}
				}
				(v48, v49, v50, v51) = (v26, a1, splat(if false { u32::MAX } else { 0 }), v25);
				'l9: loop {
					'b14: {
						v52 = any(&v48);
						if v52 {
							v58 = cne_r(v49, a2);
							v59 = and_r(v48, v58);
							v60 = any(&v59);
							if v60 {
								'b17: {
									v63 = fla((cx.fp as u64).wrapping_add(9472), 80);
									v64 = fla((cx.fp as u64).wrapping_add(12032), 80);
									v65 = (l64(a0)[first(&v59) & 7] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v59, v67);
									v69 = any(&v68);
									if v69 {
										i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, a0, v49);
										v73 = fla((cx.fp as u64).wrapping_add(24064), 80);
										cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v59, 80);
										break 'b17;
									} else {
										i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, v65, v49);
										v77 = fla((cx.fp as u64).wrapping_add(24064), 80);
										cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v59, 80);
										break 'b17;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v59, 80);
								v81 = i8c760bac6a6f4afc(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v59, v63, a3, v46, a4);
								v82 = v81;
								v83 = and_r(v59, v82);
								v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v50);
								v85 = orr_r(v51, v83);
								v86 = bic_r(v59, v85);
								v87 = fla((cx.fp as u64).wrapping_add(9524), 80);
								v88 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
								v89 = bsl_r(v86, v88, v49);
								(v48, v49, v50, v51) = (v86, v89, v84, v85);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					}
					v54 = bic_r(v26, v51);
					v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v50);
					v31 = v55;
					break 'b5;
				}
			} else {
				v31 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v29 = i80250bd69ef7ea2f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2, v15, a4);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `phase_dscan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23e8b58bcef92b79(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u64) {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v28: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	v3 = k;
	v12 = 0u64;
	v15 = lda_u64(a0, v3);
	v17 = lda_u32(add64(v15, splat64(0u64 as u64)), v3);
	v20 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v17, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v22, v23, v24, v25) = (v3, splat(0u32 as u32), splat64(v12 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v36 = clt_r(v23, v20);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b11: {
						v41 = add_r(v23, a2);
						v43 = clt_r(v41, v20);
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v43);
						v46 = lda_u64(a1, v44);
						v47 = add64(a1, splat64(12u64 as u64));
						v48 = lda_u32(v47, v44);
						v49 = mul_r(splat(8u32 as u32), v41);
						v53 = lda_u64(add64(v46, cat_w(add_r(v48, v49), R([vdupq_n_u32(0); 1]))), v44);
						v55 = bsl_w(v45, splat64(0u64 as u64), bsl_w(v44, v53, v24));
						v56 = fla((cx.fp as u64).wrapping_add(7424), 16);
						v57 = fla((cx.fp as u64).wrapping_add(7936), 16);
						ia1afffbeca2b10f2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v37, v55, a2, a3, a4);
						v59 = fla((cx.fp as u64).wrapping_add(12288), 16);
						cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(12288), &v37, 16);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(7936), &v37, 16);
						v62 = any(&v44);
						if v62 {
							v65 = lda_u64(a1, v44);
							v66 = lda_u32(v47, v44);
							v69 = add64(v65, cat_w(add_r(v66, v49), R([vdupq_n_u32(0); 1])));
							v70 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
							sta_u64(v69, v44, add64(v25, v70));
							break 'b11;
						} else {
							break 'b11;
						}
					}
					v75 = fla((cx.fp as u64).wrapping_add(7432), 16);
					v76 = ld_u64(((cx.fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
					v78 = bsl_w(v37, add64(v25, v76), v25);
					if v38 {
						v81 = bsl_r(v37, add_r(v23, splat(a3 as u32)), v23);
						(v22, v23, v24, v25) = (v37, v81, v55, v78);
						continue 'l1;
					} else {
						v28 = v78;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		v30 = cne_r(a2, splat(0u32 as u32));
		v31 = and_r(v3, v30);
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v84 = lda_u64(a1, v32);
			v86 = lda_u32(add64(a1, splat64(12u64 as u64)), v32);
			sta_u64(add64(v84, cat_w(add_r(v86, mul_r(splat(8u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v32, v28);
			v92 = lda_u64(a0, v32);
			sta_u64(add64(v92, splat64(40u64 as u64)), v32, v28);
			return ;
		} else {
			return ;
		}
	}
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i240587541699fb9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words1(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2405da3f1d57c78b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v107: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v149: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = i49b01dce98aaedee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a1); let w1 = words1(v54); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v57 = lda_u32(v24, v44);
						v59 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a2); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 1])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 1]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a1); let w1 = words1(v132); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v135 = lda_u32(v24, v118);
											v137 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a2); let w1 = words1(v135); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v100);
						v160 = lo::<1, 2>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v100);
						v171 = lo::<1, 2>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = ic1e721940ec60eae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i243c8f816eeb62d9(cx: Cx) {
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
	i63ed12972409bbe1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

