//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72da7d746ecff3d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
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
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v262: R<1>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v259: u32;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v207: R<1>;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u32;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v306: u32;
	let mut v307: u64;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: u64;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v336: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v340: R<1>;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v371: u32;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v395: u64;
	let mut v397: u32;
	let mut v398: u32;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: u32;
	let mut v407: u64;
	let mut v409: u64;
	let mut v412: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v228: u32;
	let mut v343: u32;
	let mut v416: u64;
	let mut v417: i64;
	let mut v418: i64;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<2>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v818: R<1>;
	let mut v819: u32;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v346: R<1>;
	let mut v350: R<1>;
	let mut v348: R<1>;
	let mut v422: i64;
	let mut v423: u64;
	let mut v424: i64;
	let mut v491: bool;
	let mut v808: u32;
	let mut v825: u32;
	let mut v826: u32;
	let mut v827: u64;
	let mut v829: u64;
	let mut v830: u32;
	let mut v831: u32;
	let mut v834: u32;
	let mut v835: R<1>;
	let mut v836: u32;
	let mut v837: u64;
	let mut v839: u64;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: bool;
	let mut v220: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v430: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u32;
	let mut v446: u32;
	let mut v452: u32;
	let mut v453: R<1>;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v463: u64;
	let mut v465: u64;
	let mut v467: u64;
	let mut v469: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v860: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v862: bool;
	let mut v356: R<1>;
	let mut v493: R<2>;
	let mut v503: R<2>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v497: u64;
	let mut v498: u64;
	let mut v501: R<2>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v867: R<1>;
	let mut v868: bool;
	let mut v870: u32;
	let mut v872: u32;
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v877: u32;
	let mut v885: u64;
	let mut v887: bool;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v796: u32;
	let mut v797: u32;
	let mut v798: R<1>;
	let mut v800: R<1>;
	let mut v803: R<1>;
	let mut v926: u32;
	let mut v891: R<1>;
	let mut v508: bool;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v894: u32;
	let mut v896: u32;
	let mut v898: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v907: u32;
	let mut v908: R<1>;
	let mut v909: u32;
	let mut v917: u64;
	let mut v919: bool;
	let mut v923: R<1>;
	let mut v514: R<1>;
	let mut v515: u32;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v521: bool;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v652: u32;
	let mut v653: u32;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v661: u32;
	let mut v665: u32;
	let mut v666: bool;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v679: u64;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v685: u32;
	let mut v686: u32;
	let mut v693: R<1>;
	let mut v694: u32;
	let mut v702: u64;
	let mut v705: u64;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v716: u32;
	let mut v717: u32;
	let mut v724: R<1>;
	let mut v725: u32;
	let mut v733: u64;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v739: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v742: bool;
	let mut v743: u64;
	let mut v744: u64;
	let mut v555: u64;
	let mut v557: u32;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<1>;
	let mut v750: R<1>;
	let mut v751: u32;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v758: R<1>;
	let mut v759: u32;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v767: u32;
	let mut v768: R<1>;
	let mut v609: u64;
	let mut v610: u32;
	let mut v598: R<2>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v607: R<1>;
	let mut v643: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v582: u32;
	let mut v583: R<1>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u64;
	let mut v591: u64;
	let mut v595: u32;
	let mut v616: R<2>;
	let mut v626: R<2>;
	let mut v618: u64;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v634: u32;
	let mut v637: u32;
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
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i20178be831e93d94(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i78b5b96afc93c89c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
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
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i0fec97432937a073(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v220 = v172.wrapping_add(1u32);
								if v218 {
									if ((v220 < v61)) {
										(v172, v173) = (v220, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v228 = v153.wrapping_add(1u32);
					if v209 {
						if ((v228 < v59)) {
							(v153, v154) = (v228, v207);
							continue 'l17;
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
	} else {
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v259 = v140.wrapping_add(v237.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v291 = v55.wrapping_add(v237);
								v292 = (cx.fp as u64).wrapping_add(13568);
								v293 = (cx.fp as u64).wrapping_add(57344);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v295 = (cx.fp as u64).wrapping_add(57384);
								v296 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v297 = (cx.fp as u64).wrapping_add(57440);
								v298 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v304 = v296.wrapping_add(v237.wrapping_mul(v298).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v305 = bsl_r(v236, splat(v304 as u32), v238);
								v306 = v304;
								v307 = (cx.fp as u64).wrapping_add(17664);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v306);
								v309 = (cx.fp as u64).wrapping_add(60928);
								if any(&v236) { core::ptr::copy((v309 as u64) as *const u8, (v307 as u64) as *mut u8, 88); }
								v311 = v59.wrapping_add(v291);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v313 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v314 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v320 = v313.wrapping_add(v311.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v321 = bsl_r(v236, splat(v320 as u32), v239);
								v322 = v320;
								v326 = (((base_on(&v236, (v51.wrapping_add(((v322.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v327 = (cx.fp as u64).wrapping_add(15616);
								ic118256139741625(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v307, v326);
								v329 = (cx.fp as u64).wrapping_add(80896);
								if any(&v236) { core::ptr::copy((v329 as u64) as *const u8, (v327 as u64) as *mut u8, 64); }
								if any(&v236) { core::ptr::copy((v327 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								v332 = v259.wrapping_add(8u32);
								v333 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v333 == 5u32)) {
									v338 = bsl_r(v236, splat(2u32 as u32), v240);
									v342 = v338;
									break 'b46;
								} else {
									v340 = bsl_r(v236, splat(0u32 as u32), v240);
									v342 = v340;
									break 'b46;
								}
							}
							'b67: {
								v343 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v343 == 5u32)) {
									v346 = bsl_r(v236, splat(v291 as u32), v241);
									v350 = v346;
									break 'b67;
								} else {
									v348 = bsl_r(v236, splat(0u32 as u32), v241);
									v350 = v348;
									break 'b67;
								}
							}
							v351 = (words1(v342)[first(&v236) & 15] as u32);
							v352 = (words1(v350)[first(&v236) & 15] as u32);
							v353 = i0fec97432937a073(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a1, v50, v332, v292, v351, v237, v352, 0u32, a2);
							if ((!v353)) {
								v356 = orr_r(v242, v236);
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v356, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						} else {
							v336 = any(&v236);
							if v336 {
								'b59: {
									v359 = (cx.fp as u64).wrapping_add(13312);
									v360 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v362 = (cx.fp as u64).wrapping_add(57384);
									v363 = (((v362 as u64)) as *const u32).read_unaligned();
									v364 = (cx.fp as u64).wrapping_add(57440);
									v365 = (((v364 as u64)) as *const u32).read_unaligned();
									v371 = v363.wrapping_add(v237.wrapping_mul(v365).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v372 = bsl_r(v236, splat(v371 as u32), v243);
									v373 = v371;
									v374 = (cx.fp as u64).wrapping_add(67840);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v51, v373);
									v376 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
									v378 = (cx.fp as u64).wrapping_add(59904);
									i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v374, 4294967295u32);
									v380 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
									v382 = (cx.fp as u64).wrapping_add(57856);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v378);
									v384 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
									v386 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v388 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v386 as u64) as *const u8, (v388 as u64) as *mut u8, 64);
									core::ptr::copy((v388 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									v391 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v359 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
									v393 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v359 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v397 = (((v362 as u64)) as *const u32).read_unaligned();
									v398 = (((v364 as u64)) as *const u32).read_unaligned();
									v404 = v397.wrapping_add(v237.wrapping_mul(v398).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v405 = bsl_r(v236, splat(v404 as u32), v244);
									v406 = v404;
									v407 = (cx.fp as u64).wrapping_add(25344);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v406);
									v409 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v409 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
									core::ptr::copy((v407 as u64) as *const u8, (v395 as u64) as *mut u8, 88);
									v412 = i635c1768af713e8a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v49, v59, v237);
									if ((v63 > 16u32)) {
										v416 = (cx.fp as u64).wrapping_add(22536);
										v417 = (((v416 as u64)) as *const i64).read_unaligned();
										v418 = (((v395 as u64)) as *const i64).read_unaligned();
										if ((v417 >= v418)) {
											v422 = (((v416 as u64)) as *const i64).read_unaligned();
											v423 = (v422 as u64);
											v424 = (((v395 as u64)) as *const i64).read_unaligned();
											if ((v423.wrapping_sub(((v424 as u64))) >= 262144u64)) {
												'b91: {
													v430 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v430 as u64) as *mut u8, 0, 12);
													(((v430 as u64)) as *mut u32).write_unaligned(1u32);
													v433 = (cx.fp as u64).wrapping_add(28932);
													(((v433 as u64)) as *mut u32).write_unaligned(3u32);
													v435 = (cx.fp as u64).wrapping_add(28936);
													(((v435 as u64)) as *mut u32).write_unaligned(4u32);
													v437 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v437 as u64) as *mut u8, 0, 12);
													(((v437 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(29444);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29448);
													(((v442 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v445 = (((v362 as u64)) as *const u32).read_unaligned();
													v446 = (((v364 as u64)) as *const u32).read_unaligned();
													v452 = v445.wrapping_add(v237.wrapping_mul(v446).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v453 = bsl_r(v236, splat(v452 as u32), v245);
													v454 = v452;
													v455 = (cx.fp as u64).wrapping_add(40192);
													if399e678ba470259(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, 0u32, v63, v454);
													v457 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v457 as u64) as *const u8, (v455 as u64) as *mut u8, 88);
													v459 = (cx.fp as u64).wrapping_add(32256);
													i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v455, 4294967295u32);
													v461 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v461 as u64) as *const u8, (v459 as u64) as *mut u8, 248);
													v463 = (cx.fp as u64).wrapping_add(30208);
													ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v459);
													v465 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v465 as u64) as *const u8, (v463 as u64) as *mut u8, 64);
													v467 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v463 as u64) as *const u8, (v467 as u64) as *mut u8, 64);
													v469 = (((v467 as u64)) as *const u32).read_unaligned();
													if ((v469 == 0u32)) {
														v493 = bsl_w(v236, splat64(0u64 as u64), v246);
														v503 = v493;
														break 'b91;
													} else {
														v495 = (cx.fp as u64).wrapping_add(57392);
														v496 = (((v495 as u64)) as *const u64).read_unaligned();
														v497 = (cx.fp as u64).wrapping_add(57400);
														v498 = (((v497 as u64)) as *const u64).read_unaligned();
														v501 = bsl_w(v236, splat64(8u64.wrapping_mul(v496.wrapping_add(v498)) as u64), v246);
														v503 = v501;
														break 'b91;
													}
												}
												'b105: {
													v504 = bsl_w(v236, v503, v247);
													v505 = add64(v504, splat64(128u64 as u64));
													v506 = (v412 != 0u32);
													if v506 {
														v508 = i1d1ef2cc908d1050(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, v63);
														v509 = bsl_r(v236, splat(if v508 { u32::MAX } else { 0 }), splat(if v506 { u32::MAX } else { 0 }));
														v512 = v509;
														break 'b105;
													} else {
														v512 = splat(if v506 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v336 {
														(v514, v515, v516, v517, v518, v519, v520) = (v236, 0u32, v248, v249, v250, v505, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v521 = (v515 > 0u32);
																if v521 {
																	v533 = bsl_r(v514, splat(if ((v412 == 0u32)) { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																	v536 = v533;
																	break 'b118;
																} else {
																	v536 = splat(if v521 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v537 = v536;
																v538 = bic_r(v514, v537);
																v539 = (v515 == 1u32);
																if v539 {
																	v542 = bsl_r(v538, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 }), splat(if v539 { u32::MAX } else { 0 }));
																	v545 = v542;
																	break 'b125;
																} else {
																	v545 = splat(if v539 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v548 = orr_r(v536, and_r(v545, v512));
																v549 = and_r(v514, v548);
																v550 = bic_r(v514, v549);
																v551 = bic_r(v550, v242);
																v552 = any(&v551);
																if v552 {
																	'b136: {
																		v555 = ((v515 as u64)).wrapping_mul(4u64);
																		v557 = (((v430.wrapping_add(v555) as u64)) as *const u32).read_unaligned();
																		if v552 {
																			v609 = v437.wrapping_add(v555);
																			v610 = (((v609 as u64)) as *const u32).read_unaligned();
																			if ((v557 < v610)) {
																				(v568, v569, v570, v571, v572, v573) = (v551, v557, v516, v517, v518, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v568) { core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104); }
																						v575 = (((base_on(&v568, (v362 as u64)) as u64)) as *const u32).read_unaligned();
																						v576 = (((base_on(&v568, (v364 as u64)) as u64)) as *const u32).read_unaligned();
																						v582 = v575.wrapping_add(v237.wrapping_mul(v576).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v569).wrapping_mul(128u32));
																						v583 = bsl_r(v568, splat(v582 as u32), v570);
																						v584 = v582;
																						v585 = (cx.fp as u64).wrapping_add(54016);
																						if399e678ba470259(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, a0, v237, v569, v63, v584);
																						if any(&v568) { core::ptr::copy((v457 as u64) as *const u8, (v585 as u64) as *mut u8, 88); }
																						v588 = (cx.fp as u64).wrapping_add(46080);
																						i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v585, 4294967295u32);
																						if any(&v568) { core::ptr::copy((v461 as u64) as *const u8, (v588 as u64) as *mut u8, 248); }
																						v591 = (cx.fp as u64).wrapping_add(44032);
																						ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v588);
																						if any(&v568) { core::ptr::copy((v465 as u64) as *const u8, (v591 as u64) as *mut u8, 64); }
																						if any(&v568) { core::ptr::copy((v591 as u64) as *const u8, (v467 as u64) as *mut u8, 64); }
																						v595 = (((base_on(&v568, (v467 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v595 == 0u32)) {
																							v616 = bsl_w(v568, splat64(0u64 as u64), v571);
																							v626 = v616;
																							break 'b146;
																						} else {
																							v618 = (cx.fp as u64).wrapping_add(57392);
																							v619 = (((base_on(&v568, (v618 as u64)) as u64)) as *const u64).read_unaligned();
																							v620 = (cx.fp as u64).wrapping_add(57400);
																							v621 = (((base_on(&v568, (v620 as u64)) as u64)) as *const u64).read_unaligned();
																							v624 = bsl_w(v568, splat64(8u64.wrapping_mul(v619.wrapping_add(v621)) as u64), v571);
																							v626 = v624;
																							break 'b146;
																						}
																					}
																					v627 = bsl_w(v568, v626, v572);
																					v630 = bsl_w(v568, add64(v573, add64(v627, splat64(128u64 as u64))), v573);
																					v631 = bic_r(v568, v242);
																					v632 = any(&v631);
																					if v632 {
																						v634 = v569.wrapping_add(1u32);
																						if v632 {
																							v637 = (((v609 as u64)) as *const u32).read_unaligned();
																							if ((v634 < v637)) {
																								(v568, v569, v570, v571, v572, v573) = (v631, v634, v583, v626, v627, v630);
																								continue 'l139;
																							} else {
																								(v598, v599, v600, v601) = (v630, v583, v626, v627);
																								break 'b136;
																							}
																						} else {
																							(v598, v599, v600, v601) = (v630, v583, v626, v627);
																							break 'b136;
																						}
																					} else {
																						(v598, v599, v600, v601) = (v630, v583, v626, v627);
																						break 'b136;
																					}
																				}
																			} else {
																				(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																				break 'b136;
																			}
																		} else {
																			(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																			break 'b136;
																		}
																	}
																	v602 = bic_r(v551, v242);
																	v604 = lt64(v598, v519);
																	v605 = and_r(v602, v604);
																	v606 = bsl_w(v605, v598, v519);
																	v607 = bsl_r(v605, splat(v515 as u32), v520);
																	(v560, v561, v562, v563, v564) = (v599, v600, v601, v606, v607);
																	break 'b133;
																} else {
																	(v560, v561, v562, v563, v564) = (v516, v517, v518, v519, v520);
																	break 'b133;
																}
															}
															v565 = bic_r(v514, v242);
															v566 = any(&v565);
															if v566 {
																v643 = v515.wrapping_add(1u32);
																if v566 {
																	if ((v643 < 3u32)) {
																		(v514, v515, v516, v517, v518, v519, v520) = (v565, v643, v560, v561, v562, v563, v564);
																		continue 'l112;
																	} else {
																		(v523, v524, v525, v526) = (v564, v560, v561, v562);
																		break 'b113;
																	}
																} else {
																	(v523, v524, v525, v526) = (v564, v560, v561, v562);
																	break 'b113;
																}
															} else {
																(v523, v524, v525, v526) = (v564, v560, v561, v562);
																break 'b113;
															}
														}
													} else {
														(v523, v524, v525, v526) = (splat(3u32 as u32), v248, v249, v250);
														break 'b113;
													}
												}
												v527 = bic_r(v236, v242);
												v528 = any(&v527);
												if v528 {
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v652 = (((v362 as u64)) as *const u32).read_unaligned();
													v653 = (((v364 as u64)) as *const u32).read_unaligned();
													v659 = v652.wrapping_add(v237.wrapping_mul(v653).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v660 = bsl_r(v527, splat(v659 as u32), v251);
													v661 = v659;
													v665 = (((v51.wrapping_add(((v661.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v666 = (v665 != 0u32);
													v667 = clt_r(v523, splat(3u32 as u32));
													v668 = ceq_r(v523, splat(1u32 as u32));
													v674 = and_r(v667, ceq_r(and_r(and_r(v668, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 })), splat(if v666 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v675 = and_r(v527, v674);
													v676 = any(&v675);
													if v676 {
														'b126: {
															v679 = (cx.fp as u64).wrapping_add(43520);
															v682 = add64(splat64(v430 as u64), mul64(cat_w(v523, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v683 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
															v685 = (((v362 as u64)) as *const u32).read_unaligned();
															v686 = (((v364 as u64)) as *const u32).read_unaligned();
															v693 = bsl_r(v675, add_r(splat(v685 as u32), mul_r(add_r(splat(v237.wrapping_mul(v686).wrapping_add(0u32).wrapping_mul(6u32) as u32), v683), splat(128u32 as u32))), v252);
															v694 = (words1(v693)[first(&v675) & 15] as u32);
															i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v51, v694);
															core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
															i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v374, 4294967295u32);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
															ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v378);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
															core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															v702 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v386 as u64) as *const u8, (v702 as u64) as *mut u8, 64);
															core::ptr::copy((v702 as u64) as *const u8, (v679 as u64) as *mut u8, 64);
															v705 = (cx.fp as u64).wrapping_add(47616);
															v706 = v668;
															v707 = and_r(v675, v706);
															v708 = bic_r(v675, v706);
															v709 = bsl_w(v707, splat64(v679 as u64), v253);
															v710 = any(&v708);
															if v710 {
																v713 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v708, v523), 4);
																v714 = add_r(v713, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
																v716 = (((v362 as u64)) as *const u32).read_unaligned();
																v717 = (((v364 as u64)) as *const u32).read_unaligned();
																v724 = bsl_r(v708, add_r(splat(v716 as u32), mul_r(add_r(splat(v237.wrapping_mul(v717).wrapping_add(0u32).wrapping_mul(6u32) as u32), v714), splat(128u32 as u32))), v254);
																v725 = (words1(v724)[first(&v708) & 15] as u32);
																i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v51, v725);
																core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
																i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v374, 4294967295u32);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
																ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v378);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
																core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																v733 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v386 as u64) as *const u8, (v733 as u64) as *mut u8, 64);
																v735 = bsl_w(v708, splat64(v733 as u64), v709);
																(v738, v739) = (v735, v724);
																break 'b126;
															} else {
																(v738, v739) = (v709, v254);
																break 'b126;
															}
														}
														{ let f = l64(v738); core::ptr::copy(f[first(&v675) & 15] as *const u8, (v705 as u64) as *mut u8, 64); }
														v742 = (words1(cne_r(v523, splat(1u32 as u32)))[first(&v675) & 15] != 0);
														v743 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v679, v705, v742);
														v744 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v359, v359, false);
														if ((v743 < v744)) {
															core::ptr::copy((v679 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
															core::ptr::copy((v705 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
															v750 = bsl_r(v708, splat(18u32 as u32), bsl_r(v707, splat(0u32 as u32), v255));
															v751 = (words1(v750)[first(&v675) & 15] as u32);
															v752 = bsl_r(v675, splat(v751 as u32), splat(0u32 as u32));
															v754 = ceq_r(v523, splat(0u32 as u32));
															v755 = and_r(v675, v754);
															v756 = bic_r(v675, v754);
															v758 = bsl_r(v756, splat(1u32 as u32), bsl_r(v755, splat(0u32 as u32), v256));
															v759 = (words1(v758)[first(&v675) & 15] as u32);
															v760 = bsl_r(v675, splat(v759 as u32), splat(0u32 as u32));
															v761 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															v762 = bsl_r(v675, v761, splat(0u32 as u32));
															v763 = bsl_r(v707, splat(0u32 as u32), v257);
															v764 = ld_u32(base_on(&v708, 0u64.wrapping_add((v430 as u64))), ix_on(v708, v523), 4);
															v766 = bsl_r(v708, add_r(v764, splat(1u32 as u32)), v763);
															v767 = (words1(v766)[first(&v675) & 15] as u32);
															v768 = bsl_r(v675, splat(v767 as u32), splat(0u32 as u32));
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, v752, v760, v762, v768, v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v750, v758, v766);
															break 'b59;
														} else {
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v255, v256, v257);
															break 'b59;
														}
													} else {
														(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v252, v253, v254, v255, v256, v257);
														break 'b59;
													}
												} else {
													(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v251, v252, v253, v254, v255, v256, v257);
													break 'b59;
												}
											} else {
												(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
												break 'b59;
											}
										} else {
											(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
											break 'b59;
										}
									} else {
										(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
										break 'b59;
									}
								}
								v491 = any(&v473);
								if v491 {
									(((a1.wrapping_add(((v259.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v474)[last(&v473)] as u32));
									(((a1.wrapping_add(((v259.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v475)[last(&v473)] as u32));
									v779 = v259.wrapping_add(8u32);
									v780 = (words1(v476)[first(&v473) & 15] as u32);
									v781 = i1c871c83932c1481(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v473, a1, v50, v779, v391, 0u32, v237, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 1]));
									v784 = and_r(v473, v783);
									v785 = orr_r(v242, v784);
									v786 = bic_r(v473, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v474, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v796 = v259.wrapping_add(72u32);
												v797 = (words1(v477)[first(&v792) & 15] as u32);
												v798 = i1c871c83932c1481(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v796, v393, 0u32, v237, v797, 0u32, a2);
												v800 = bsl_r(v792, ceq_r(v798, R([vdupq_n_u32(0); 1])), v790);
												v803 = v800;
												break 'b100;
											} else {
												v803 = v790;
												break 'b100;
											}
										}
										v804 = v803;
										v805 = and_r(v786, v804);
										v806 = orr_r(v785, v805);
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v806, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									} else {
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v785, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									}
								} else {
									(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
									break 'b49;
								}
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						}
					}
					v288 = bic_r(v236, v268);
					v289 = any(&v288);
					if v289 {
						v808 = v237.wrapping_add(1u32);
						if v289 {
							if ((v808 < v59)) {
								(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v288, v808, v269, v270, v271, v272, v268, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287);
								continue 'l18;
							} else {
								v262 = v268;
								break 'b19;
							}
						} else {
							v262 = v268;
							break 'b19;
						}
					} else {
						v262 = v268;
						break 'b19;
					}
				}
			} else {
				v262 = v20;
				break 'b19;
			}
		}
		v263 = bic_r(v9, v262);
		v264 = any(&v263);
		if v264 {
			if v264 {
				if v73 {
					(v818, v819, v820, v821, v822, v823) = (v263, 0u32, splat(v19 as u32), v262, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v825 = v150.wrapping_add(v819.wrapping_mul(200u32));
							v826 = v825.wrapping_add(8u32);
							v827 = (cx.fp as u64).wrapping_add(57344);
							if any(&v818) { core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104); }
							v829 = (cx.fp as u64).wrapping_add(57392);
							v830 = (((base_on(&v818, (v829 as u64)) as u64)) as *const u32).read_unaligned();
							v831 = 2u32.wrapping_mul(v819);
							v834 = v830.wrapping_add(v831.wrapping_add(0u32).wrapping_mul(128u32));
							v835 = bsl_r(v818, splat(v834 as u32), v820);
							v836 = v834;
							v837 = (cx.fp as u64).wrapping_add(67840);
							i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v836);
							v839 = (cx.fp as u64).wrapping_add(76288);
							if any(&v818) { core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88); }
							v841 = (cx.fp as u64).wrapping_add(59904);
							i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
							v843 = (cx.fp as u64).wrapping_add(88064);
							if any(&v818) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248); }
							v845 = (cx.fp as u64).wrapping_add(57856);
							ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
							v847 = (cx.fp as u64).wrapping_add(85504);
							if any(&v818) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64); }
							v849 = (cx.fp as u64).wrapping_add(70656);
							if any(&v818) { core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v851 = (cx.fp as u64).wrapping_add(13312);
							if any(&v818) { core::ptr::copy((v849 as u64) as *const u8, (v851 as u64) as *mut u8, 64); }
							v853 = i0fec97432937a073(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v826, v851, 1u32, v819, 0u32, 0u32, a2);
							if ((!v853)) {
								v860 = orr_r(v821, v818);
								(v864, v865, v866) = (v860, v822, v823);
								break 'b86;
							} else {
								v862 = any(&v818);
								if v862 {
									v870 = v825.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
									v872 = (((v829 as u64)) as *const u32).read_unaligned();
									v875 = v872.wrapping_add(v831.wrapping_add(1u32).wrapping_mul(128u32));
									v876 = bsl_r(v818, splat(v875 as u32), v822);
									v877 = v875;
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v877);
									core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
									i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
									core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									v885 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v849 as u64) as *const u8, (v885 as u64) as *mut u8, 64);
									v887 = i0fec97432937a073(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v870, v885, 1u32, v819, 1u32, 0u32, a2);
									if ((!v887)) {
										v891 = orr_r(v821, v818);
										(v864, v865, v866) = (v891, v876, v823);
										break 'b86;
									} else {
										if v862 {
											v894 = v825.wrapping_add(136u32);
											v896 = v59.wrapping_add(v65).wrapping_add(v819);
											core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
											v898 = (cx.fp as u64).wrapping_add(57384);
											v899 = (((v898 as u64)) as *const u32).read_unaligned();
											v900 = (cx.fp as u64).wrapping_add(57440);
											v901 = (((v900 as u64)) as *const u32).read_unaligned();
											v907 = v899.wrapping_add(v896.wrapping_mul(v901).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v908 = bsl_r(v818, splat(v907 as u32), v823);
											v909 = v907;
											i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v909);
											core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
											i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
											ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
											core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											v917 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v849 as u64) as *const u8, (v917 as u64) as *mut u8, 64);
											v919 = i0fec97432937a073(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v894, v917, 0u32, v896, 0u32, 0u32, a2);
											if ((!v919)) {
												v923 = orr_r(v821, v818);
												(v864, v865, v866) = (v923, v876, v908);
												break 'b86;
											} else {
												(v864, v865, v866) = (v821, v876, v908);
												break 'b86;
											}
										} else {
											(v864, v865, v866) = (v821, v876, v823);
											break 'b86;
										}
									}
								} else {
									(v864, v865, v866) = (v821, v822, v823);
									break 'b86;
								}
							}
						}
						v867 = bic_r(v818, v864);
						v868 = any(&v867);
						if v868 {
							v926 = v819.wrapping_add(1u32);
							if v868 {
								if ((v926 < v55)) {
									(v818, v819, v820, v821, v822, v823) = (v867, v926, v835, v864, v865, v866);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7333d0d115aa1a42(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v63 = i9248c2d6bd223f17(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i9248c2d6bd223f17(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, splat(a3 as u32)), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i737acfa87879ce0e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v3 = k;
		v11 = ifc5c03f7b07d49f5(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, splat(a4 as u32));
		v13 = ceq_r(v11, R([vdupq_n_u32(0); 1]));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a3, splat64(60u64 as u64));
				v19 = lda_u32(v18, v15);
				v21 = ceq_r(v19, splat(4294967295u32 as u32));
				v22 = bic_r(v15, v21);
				v23 = any(&v22);
				if v23 {
					v28 = lda_u32(v18, v22);
					v29 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v22, a3, splat(a4 as u32), v28);
					v30 = bsl_w(v22, v29, splat64((0i64 as i64) as u64));
					v33 = v30;
					break 'b6;
				} else {
					v33 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v35, v36, v37, v38) = (v15, a1, splat(if false { u32::MAX } else { 0 }), v14);
			'l7: loop {
				'b12: {
					v39 = any(&v35);
					if v39 {
						v45 = cne_r(v36, a2);
						v46 = and_r(v35, v45);
						v47 = any(&v46);
						if v47 {
							v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
							i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v36);
							v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
							v56 = i774f3feb8c5a8324(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, v50, a3, v33, splat(a4 as u32));
							v57 = v56;
							v58 = and_r(v46, v57);
							v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v37);
							v60 = orr_r(v38, v58);
							v61 = bic_r(v46, v60);
							v62 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v63 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v64 = bsl_r(v61, v63, v36);
							(v35, v36, v37, v38) = (v61, v64, v59, v60);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v15, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v26 = v42;
				break 'b5;
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `ch_rules`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73ca0a171a65f9be(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = ib766982a0d7eac6a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73f1359bb1d838ac(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v3 = k;
		v11 = ifc5c03f7b07d49f5(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v13 = ceq_r(v11, R([vdupq_n_u32(0); 1]));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a3, splat64(60u64 as u64));
				v19 = lda_u32(v18, v15);
				v21 = ceq_r(v19, splat(4294967295u32 as u32));
				v22 = bic_r(v15, v21);
				v23 = any(&v22);
				if v23 {
					v28 = lda_u32(v18, v22);
					v29 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v22, a3, a4, v28);
					v30 = bsl_w(v22, v29, splat64((0i64 as i64) as u64));
					v33 = v30;
					break 'b6;
				} else {
					v33 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v35, v36, v37, v38) = (v15, splat(a1 as u32), splat(if false { u32::MAX } else { 0 }), v14);
			'l7: loop {
				'b12: {
					v39 = any(&v35);
					if v39 {
						v45 = cne_r(v36, a2);
						v46 = and_r(v35, v45);
						v47 = any(&v46);
						if v47 {
							v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
							i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v36);
							v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
							v56 = i774f3feb8c5a8324(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, v50, a3, v33, a4);
							v57 = v56;
							v58 = and_r(v46, v57);
							v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v37);
							v60 = orr_r(v38, v58);
							v61 = bic_r(v46, v60);
							v62 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v63 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v64 = bsl_r(v61, v63, v36);
							(v35, v36, v37, v38) = (v61, v64, v59, v60);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v15, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v26 = v42;
				break 'b5;
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73f775e444c5575b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i341fd69af85a4e05(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `wave_gate_lowest_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i744d8fa36c71b507(cx: Cx) {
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
	i119620cd5e386c24(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i749af6a948448c92(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = i0daa536ec3e9aaef(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v24 = clt_r(v17, v22);
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i91a19603e060d740(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, v22);
			v36 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v26);
			v40 = bsl_r(v26, add_r(add_r(v22, mul_r(v31, v36)), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i762d19eaf3f5c383(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	v0 = k;
	v10 = lda_u64(add64(a0, splat64(240u64 as u64)), v0);
	v12 = lda_u32(add64(a0, splat64(344u64 as u64)), v0);
	v14 = lda_u32(add64(a0, splat64(324u64 as u64)), v0);
	v15 = add_r(v14, a1);
	v16 = add64(a0, splat64(304u64 as u64));
	v17 = lda_u32(v16, v0);
	v24 = lda_u32(add64(v10, cat_w(add_r(v12, mul_r(splat(4u32 as u32), add_r(mul_r(v15, v17), a2))), R([vdupq_n_u32(0); 1]))), v0);
	v25 = lda_u32(v16, v0);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i769402dda3bb7b03(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(6912), 352);
	i435f884455d8a5e1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, splat64(v21 as u64), splat(a4 as u32));
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
	v26 = fla((cx.fp as u64).wrapping_add(18432), 352);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7694a6538bc99593(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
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
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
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
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76b6edd5eec147e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = icc1307c379d4d20c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7733d3924420e3ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i1eaea4150f245812(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i773d9bfaa67011d6(cx: Cx) {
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
	i3dfe5ffe12991cd1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i774f3feb8c5a8324(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = ic83766a227ce1a51(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i3297cc01b6503a67(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 1]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = ib6700e56cadd5e40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i775899108892243e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i086bffa662bc231e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i91d4443f42724310(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v128, v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i7bdb8cecaed25c2f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v124, v125);
			v141 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v94, 352);
			i204fe5c33cae9832(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v124, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7773411df7fe93d8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v107: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v102: u32;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v94: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v196: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v157: i64;
	let mut v159: R<1>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v185: u32;
	let mut v221: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v177: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v291: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v283: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b23: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b23;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b23;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b15: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				'b22: {
					if v34 {
						if ((0u32 < a3)) {
							(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
							'l24: loop {
								'b36: {
									v116 = (((base_on(&v109, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v122 = (((base_on(&v109, (a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v123 = bsl_r(v109, splat(v122 as u32), v111);
									v124 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v123.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v125 = any(&v109);
									if v125 {
										(v137, v138, v139, v140) = (v109, v124, 0u32, v112);
										'l35: loop {
											'b46: {
												v141 = v138;
												v142 = and_r(v137, v141);
												v143 = any(&v142);
												if v143 {
													v157 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v142, a2, v110, v139);
													v159 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v160 = 8u32.wrapping_mul(v139);
													v161 = add_r(v159, splat(v160 as u32));
													v164 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v142, v161), 1);
													v166 = bsl_w(v142, v164, v140);
													v168 = bsl_r(v142, eq64(splat64(v157 as u64), v166), v138);
													(v171, v172) = (v168, v166);
													break 'b46;
												} else {
													(v171, v172) = (v138, v140);
													break 'b46;
												}
											}
											v173 = bsl_r(v137, v171, v138);
											v174 = bic_r(v137, v113);
											v175 = any(&v174);
											if v175 {
												v177 = v139.wrapping_add(1u32);
												if v175 {
													if ((v177 < 4u32)) {
														(v137, v138, v139, v140) = (v174, v173, v177, v172);
														continue 'l35;
													} else {
														(v145, v146) = (v173, v172);
														break 'b36;
													}
												} else {
													(v145, v146) = (v173, v172);
													break 'b36;
												}
											} else {
												(v145, v146) = (v173, v172);
												break 'b36;
											}
										}
									} else {
										(v145, v146) = (v124, v112);
										break 'b36;
									}
								}
								v147 = bic_r(v109, v113);
								v148 = v145;
								v149 = and_r(v147, v148);
								v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v114);
								v151 = orr_r(v113, v149);
								v152 = bic_r(v109, v151);
								v153 = any(&v152);
								if v153 {
									v185 = v110.wrapping_add(1u32);
									if v153 {
										if ((v185 < a3)) {
											(v109, v110, v111, v112, v113, v114) = (v152, v185, v123, v146, v151, v150);
											continue 'l24;
										} else {
											(v127, v128) = (v151, v150);
											break 'b22;
										}
									} else {
										(v127, v128) = (v151, v150);
										break 'b22;
									}
								} else {
									(v127, v128) = (v151, v150);
									break 'b22;
								}
							}
						} else {
							(v127, v128) = (v31, v32);
							break 'b22;
						}
					} else {
						(v127, v128) = (v31, v32);
						break 'b22;
					}
				}
				v129 = bic_r(v33, v127);
				v130 = any(&v129);
				if v130 {
					if ((a4 == 4294967295u32)) {
						v196 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v128);
						v107 = v196;
						break 'b15;
					} else {
						if v130 {
							v199 = fla((cx.fp as u64).wrapping_add(6912), 352);
							v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v202 = add_r(v201, splat(0u32 as u32));
							v205 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v202), 1);
							v206 = v205;
							v207 = fla((cx.fp as u64).wrapping_add(18176), 352);
							i84f43b044f1c257b(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v129, a0, splat(a4 as u32), 0u32, v206);
							v209 = fla((cx.fp as u64).wrapping_add(59904), 352);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v129, 352);
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v129, 352);
							v212 = icda24d8a36cc37a9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v129, v199);
							(v215, v216, v217, v218, v219, v220) = (v129, v212, splat64(v19 as u64), splat64(v19 as u64), v127, v128);
							'l45: loop {
								'b57: {
									v221 = any(&v215);
									if v221 {
										v229 = cne_r(v216, splat(4294967295u32 as u32));
										v230 = and_r(v215, v229);
										v231 = any(&v230);
										if v231 {
											'b65: {
												if v231 {
													(v236, v237, v238, v239, v240) = (v230, splat(if true { u32::MAX } else { 0 }), 1u32, v217, v218);
													'l64: loop {
														'b70: {
															v241 = v237;
															v242 = and_r(v236, v241);
															v243 = any(&v242);
															if v243 {
																v258 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, a0, a4, v216);
																v259 = fla((cx.fp as u64).wrapping_add(37120), 80);
																idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, a0, v258);
																v261 = fla((cx.fp as u64).wrapping_add(49152), 80);
																cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v242, 80);
																v263 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, v259, v216, splat(v238 as u32));
																v264 = bsl_w(v242, v263, v239);
																v265 = 8u32.wrapping_mul(v238);
																v266 = add_r(v201, splat(v265 as u32));
																v269 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v266), 1);
																v271 = bsl_w(v242, v269, v240);
																v273 = bsl_r(v242, eq64(v264, v271), v237);
																(v276, v277, v278) = (v273, v264, v271);
																break 'b70;
															} else {
																(v276, v277, v278) = (v237, v239, v240);
																break 'b70;
															}
														}
														v279 = bsl_r(v236, v276, v237);
														v280 = bic_r(v236, v219);
														v281 = any(&v280);
														if v281 {
															v283 = v238.wrapping_add(1u32);
															if v281 {
																if ((v283 < 4u32)) {
																	(v236, v237, v238, v239, v240) = (v280, v279, v283, v277, v278);
																	continue 'l64;
																} else {
																	(v245, v246, v247) = (v279, v277, v278);
																	break 'b65;
																}
															} else {
																(v245, v246, v247) = (v279, v277, v278);
																break 'b65;
															}
														} else {
															(v245, v246, v247) = (v279, v277, v278);
															break 'b65;
														}
													}
												} else {
													(v245, v246, v247) = (splat(if true { u32::MAX } else { 0 }), v217, v218);
													break 'b65;
												}
											}
											v248 = bic_r(v230, v219);
											v249 = v245;
											v250 = and_r(v248, v249);
											v251 = bsl_r(v250, splat(if false { u32::MAX } else { 0 }), v220);
											v252 = orr_r(v219, v250);
											v253 = bic_r(v230, v252);
											v254 = any(&v253);
											if v254 {
												v291 = icda24d8a36cc37a9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v253, v199);
												(v215, v216, v217, v218, v219, v220) = (v253, v291, v246, v247, v252, v251);
												continue 'l45;
											} else {
												(v223, v224) = (v252, v251);
												break 'b57;
											}
										} else {
											(v223, v224) = (v219, v220);
											break 'b57;
										}
									} else {
										(v223, v224) = (v219, v220);
										break 'b57;
									}
								}
								v225 = bic_r(v129, v223);
								v226 = bsl_r(v225, splat(if true { u32::MAX } else { 0 }), v224);
								v107 = v226;
								break 'b15;
							}
						} else {
							v107 = v128;
							break 'b15;
						}
					}
				} else {
					v107 = v128;
					break 'b15;
				}
			} else {
				v107 = v32;
				break 'b15;
			}
		}
		return v107;
	}
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777ce92c617f84b6(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ibacecba51bd9fc2c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `phase_dscan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7786a6e3a5457fae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u64) {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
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
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v91: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: u32;
	v3 = k;
	v12 = 0u64;
	v15 = lda_u64(a0, v3);
	v17 = lda_u32(add64(v15, splat64(0u64 as u64)), v3);
	v20 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v17, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v22, v23, v24, v25) = (v3, 0u32, splat64(v12 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v36 = clt_r(splat(v23 as u32), v20);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b11: {
						v41 = add_r(splat(v23 as u32), a2);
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
						iae6065fa8434ebce(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v37, v55, a2, a3, a4);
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
						v80 = v23.wrapping_add(a3);
						(v22, v23, v24, v25) = (v37, v80, v55, v78);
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
			v83 = lda_u64(a1, v32);
			v85 = lda_u32(add64(a1, splat64(12u64 as u64)), v32);
			sta_u64(add64(v83, cat_w(add_r(v85, mul_r(splat(8u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v32, v28);
			v91 = lda_u64(a0, v32);
			sta_u64(add64(v91, splat64(40u64 as u64)), v32, v28);
			return ;
		} else {
			return ;
		}
	}
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7794db20b3603db1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v28: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v6 = (cx.fp as u64).wrapping_add(7424);
		v7 = (cx.fp as u64).wrapping_add(12032);
		id1a399ca66104d25(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = (cx.fp as u64).wrapping_add(7560);
		v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
		if v16 {
			v28 = 0u32;
			break 'b3;
		} else {
			v19 = (cx.fp as u64).wrapping_add(7552);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (cx.fp as u64).wrapping_add(7532);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v25 = (((v14.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 < v22)) {
				v28 = v22;
				break 'b3;
			} else {
				v28 = 0u32;
				break 'b3;
			}
		}
	}
	return v28;
}

