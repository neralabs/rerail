//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9d5ba971e64dfaf8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v72: u32;
	let mut v73: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u32;
	let mut v116: u32;
	let mut v119: i64;
	let mut v122: i32;
	let mut v126: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: i64;
	let mut v134: i32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v141: i64;
	let mut v144: i32;
	let mut v148: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v153: bool;
	let mut v245: bool;
	let mut v100: u32;
	let mut v108: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v247: R<2>;
	let mut v163: R<2>;
	let mut v166: R<4>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v258: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v179: bool;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v283: u32;
	let mut v284: u32;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v296: u32;
	let mut v298: u64;
	let mut v301: R<2>;
	let mut v302: u32;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v181: R<2>;
	let mut v308: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v356: u64;
	let mut v359: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v365: u32;
	let mut v366: u32;
	let mut v372: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: u64;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v324: R<2>;
	let mut v744: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v309: u32;
	let mut v383: u64;
	let mut v384: i64;
	let mut v385: i64;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v314: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: u64;
	let mut v394: i64;
	let mut v395: u64;
	let mut v396: i64;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v736: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: u64;
	let mut v757: u64;
	let mut v758: u32;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v763: u64;
	let mut v764: u32;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: u64;
	let mut v774: u64;
	let mut v776: u64;
	let mut v778: u64;
	let mut v780: u32;
	let mut v781: u32;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v315: u32;
	let mut v316: u32;
	let mut v317: u32;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v405: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: u64;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u32;
	let mut v427: R<2>;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v444: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v791: R<2>;
	let mut v793: u32;
	let mut v797: u32;
	let mut v805: u64;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v818: R<2>;
	let mut v463: u64;
	let mut v456: u64;
	let mut v457: u64;
	let mut v458: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v826: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v829: u32;
	let mut v836: u32;
	let mut v844: u64;
	let mut v846: u32;
	let mut v847: u32;
	let mut v848: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v464: u64;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v694: R<2>;
	let mut v698: R<2>;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: u32;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v856: R<2>;
	let mut v470: u32;
	let mut v471: bool;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v480: R<2>;
	let mut v722: u32;
	let mut v723: u32;
	let mut v724: u32;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v730: R<2>;
	let mut v481: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v483: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v522: bool;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v614: u64;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v620: u32;
	let mut v621: u32;
	let mut v628: u32;
	let mut v636: u64;
	let mut v639: u64;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v524: R<4>;
	let mut v585: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v648: u32;
	let mut v649: u32;
	let mut v656: u32;
	let mut v664: u64;
	let mut v666: R<4>;
	let mut v669: R<4>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v547: R<2>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v550: u32;
	let mut v551: u32;
	let mut v554: u64;
	let mut v557: u64;
	let mut v561: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v672: bool;
	let mut v673: u64;
	let mut v674: u64;
	let mut v573: u64;
	let mut v566: u64;
	let mut v567: u64;
	let mut v568: u64;
	let mut v569: u64;
	let mut v571: u64;
	let mut v680: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v691: R<2>;
	let mut v576: R<4>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v581: R<2>;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(248u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v52)) {
			v72 = 0u32;
			'l3: loop {
				'b10: {
					v73 = any(&v9);
					if v73 {
						v83 = 0u32;
						'l9: loop {
							v84 = (cx.fp as u64).wrapping_add(12800);
							i2664d8829fc47f09(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, v47, v72, v83);
							v86 = (cx.fp as u64).wrapping_add(62976);
							core::ptr::copy((v86 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
							v88 = (cx.fp as u64).wrapping_add(57856);
							core::ptr::copy((v47 as u64) as *const u8, (v88 as u64) as *mut u8, 104);
							v90 = (cx.fp as u64).wrapping_add(57904);
							v91 = (((v90 as u64)) as *const u32).read_unaligned();
							ic074f491444128ec(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v9, a0, v84, v91.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v83).wrapping_mul(128u32)));
							if v73 {
								v100 = v83.wrapping_add(1u32);
								if v73 {
									if ((v100 < 2u32)) {
										v83 = v100;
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
				if v73 {
					v108 = v72.wrapping_add(1u32);
					if v73 {
						if ((v108 < v52)) {
							v72 = v108;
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
	v76 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v77 = (v76 as u32);
	if ((v54 == 2u32)) {
		v116 = v77.wrapping_add(8u32);
		v119 = (((v116 & ((!3u32)))) as i64);
		v122 = (((a1.wrapping_add(((v116 as u64))) as u64)) as *const i32).read_unaligned();
		v126 = (v119.wrapping_add((((v122 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v150, v151, v152) = (v9, splat(0u32 as u32), v18);
		'l11: loop {
			v153 = any(&v150);
			if v153 {
				v156 = clt_r(v151, splat(v56 as u32));
				v157 = and_r(v150, v156);
				v158 = any(&v157);
				if v158 {
					v163 = add_r(add_r(splat(v126 as u32), mul_r(v151, splat(24u32 as u32))), splat(16u32 as u32));
					v166 = cat_w(and_r(v163, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v157, v163), 1);
					v173 = lo::<2, 4>(add64(v166, mul64(sx64(v169), splat64((8i64 as i64) as u64))));
					(v176, v177, v178) = (v157, splat(0u32 as u32), v152);
					'l34: loop {
						'b48: {
							v179 = any(&v176);
							if v179 {
								v186 = clt_r(v177, splat(v58 as u32));
								v187 = and_r(v176, v186);
								v188 = any(&v187);
								if v188 {
									v192 = add_r(v173, mul_r(v177, splat(64u32 as u32)));
									v193 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v193 as u64) as *mut u8, 104);
									v195 = (cx.fp as u64).wrapping_add(57896);
									v196 = (((v195 as u64)) as *const u32).read_unaligned();
									v197 = (cx.fp as u64).wrapping_add(57952);
									v198 = (((v197 as u64)) as *const u32).read_unaligned();
									v204 = add_r(splat(v196 as u32), mul_r(add_r(mul_r(add_r(mul_r(v151, splat(v198 as u32)), v177), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v205 = (cx.fp as u64).wrapping_add(68352);
									v206 = (words2(v204)[first(&v187) & 7] as u32);
									ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v48, v206);
									v208 = (cx.fp as u64).wrapping_add(76800);
									core::ptr::copy((v208 as u64) as *const u8, (v205 as u64) as *mut u8, 88);
									v210 = (cx.fp as u64).wrapping_add(60416);
									i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v205, 4294967295u32);
									v212 = (cx.fp as u64).wrapping_add(88576);
									core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 248);
									v214 = (cx.fp as u64).wrapping_add(58368);
									ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v187, v210);
									v216 = (cx.fp as u64).wrapping_add(86016);
									core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 64);
									v218 = (cx.fp as u64).wrapping_add(71168);
									core::ptr::copy((v214 as u64) as *const u8, (v218 as u64) as *mut u8, 64);
									v220 = (cx.fp as u64).wrapping_add(13568);
									core::ptr::copy((v218 as u64) as *const u8, (v220 as u64) as *mut u8, 64);
									v222 = (words2(v192)[first(&v187) & 7] as u32);
									v223 = (words2(v151)[first(&v187) & 7] as u32);
									v224 = (words2(v177)[first(&v187) & 7] as u32);
									v225 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v187, a1, v47, v222, v220, 0u32, v223, 0u32, v224, a2);
									v227 = ceq_r(v225, R([vdupq_n_u32(0); 2]));
									v228 = and_r(v187, v227);
									v229 = orr_r(v178, v228);
									v230 = bic_r(v187, v229);
									v231 = any(&v230);
									if v231 {
										v235 = bsl_r(v230, add_r(v177, splat(1u32 as u32)), v177);
										(v176, v177, v178) = (v230, v235, v229);
										continue 'l34;
									} else {
										v181 = v229;
										break 'b48;
									}
								} else {
									v181 = v178;
									break 'b48;
								}
							} else {
								v181 = v178;
								break 'b48;
							}
						}
						v182 = bic_r(v157, v181);
						v183 = any(&v182);
						if v183 {
							v239 = bsl_r(v182, add_r(v151, splat(1u32 as u32)), v151);
							(v150, v151, v152) = (v182, v239, v181);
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
		v128 = v77.wrapping_add(32u32);
		v129 = (!7u32);
		v131 = (((v128 & v129)) as i64);
		v134 = (((a1.wrapping_add(((v128 as u64))) as u64)) as *const i32).read_unaligned();
		v138 = (v131.wrapping_add((((v134 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v139 = v77.wrapping_add(40u32);
		v141 = (((v139 & v129)) as i64);
		v144 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const i32).read_unaligned();
		v148 = (v141.wrapping_add((((v144 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v242, v243, v244) = (v9, splat(0u32 as u32), v18);
		'l12: loop {
			'b29: {
				v245 = any(&v242);
				if v245 {
					v252 = clt_r(v243, splat(v56 as u32));
					v253 = and_r(v242, v252);
					v254 = any(&v253);
					if v254 {
						'b52: {
							v258 = add_r(splat(v138 as u32), mul_r(v243, splat(136u32 as u32)));
							if ((v54 == 3u32)) {
								'b49: {
									v262 = add_r(splat(v52 as u32), v243);
									v263 = (cx.fp as u64).wrapping_add(13824);
									v264 = (cx.fp as u64).wrapping_add(57856);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v266 = (cx.fp as u64).wrapping_add(57896);
									v267 = (((v266 as u64)) as *const u32).read_unaligned();
									v268 = (cx.fp as u64).wrapping_add(57952);
									v269 = (((v268 as u64)) as *const u32).read_unaligned();
									v275 = add_r(splat(v267 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v269 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
									v276 = (cx.fp as u64).wrapping_add(17920);
									v277 = (words2(v275)[first(&v253) & 7] as u32);
									ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v277);
									v279 = (cx.fp as u64).wrapping_add(61440);
									core::ptr::copy((v279 as u64) as *const u8, (v276 as u64) as *mut u8, 88);
									v281 = add_r(splat(v56 as u32), v262);
									core::ptr::copy((v47 as u64) as *const u8, (v264 as u64) as *mut u8, 104);
									v283 = (((v266 as u64)) as *const u32).read_unaligned();
									v284 = (((v268 as u64)) as *const u32).read_unaligned();
									v291 = add_r(add_r(splat(v283 as u32), mul_r(add_r(mul_r(add_r(mul_r(v281, splat(v284 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
									v294 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v253, v291), 1);
									v295 = (cx.fp as u64).wrapping_add(15872);
									v296 = (words2(v294)[first(&v253) & 7] as u32);
									ifc203166f2fb8c84(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v276, v296);
									v298 = (cx.fp as u64).wrapping_add(81408);
									core::ptr::copy((v298 as u64) as *const u8, (v295 as u64) as *mut u8, 64);
									core::ptr::copy((v295 as u64) as *const u8, (v263 as u64) as *mut u8, 64);
									v301 = add_r(v258, splat(8u32 as u32));
									v302 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v302 == 5u32)) {
										v308 = 2u32;
										break 'b49;
									} else {
										v308 = 0u32;
										break 'b49;
									}
								}
								'b66: {
									v309 = (((v263 as u64)) as *const u32).read_unaligned();
									if ((v309 == 5u32)) {
										v314 = v262;
										break 'b66;
									} else {
										v314 = splat(0u32 as u32);
										break 'b66;
									}
								}
								v315 = (words2(v301)[first(&v253) & 7] as u32);
								v316 = (words2(v243)[first(&v253) & 7] as u32);
								v317 = (words2(v314)[first(&v253) & 7] as u32);
								v318 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, a1, v47, v315, v263, v308, v316, v317, 0u32, a2);
								v320 = ceq_r(v318, R([vdupq_n_u32(0); 2]));
								v321 = and_r(v253, v320);
								v322 = orr_r(v244, v321);
								v324 = v322;
								break 'b52;
							} else {
								if v254 {
									'b61: {
										v328 = (cx.fp as u64).wrapping_add(13568);
										v329 = (cx.fp as u64).wrapping_add(57856);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v331 = (cx.fp as u64).wrapping_add(57896);
										v332 = (((v331 as u64)) as *const u32).read_unaligned();
										v333 = (cx.fp as u64).wrapping_add(57952);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										v340 = add_r(splat(v332 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v334 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v341 = (cx.fp as u64).wrapping_add(68352);
										v342 = (words2(v340)[first(&v253) & 7] as u32);
										ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v48, v342);
										v344 = (cx.fp as u64).wrapping_add(76800);
										core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
										v346 = (cx.fp as u64).wrapping_add(60416);
										i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v341, 4294967295u32);
										v348 = (cx.fp as u64).wrapping_add(88576);
										core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
										v350 = (cx.fp as u64).wrapping_add(58368);
										ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v253, v346);
										v352 = (cx.fp as u64).wrapping_add(86016);
										core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
										v354 = (cx.fp as u64).wrapping_add(71168);
										core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
										v356 = (cx.fp as u64).wrapping_add(15616);
										core::ptr::copy((v354 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
										core::ptr::copy((v356 as u64) as *const u8, (v328 as u64) as *mut u8, 64);
										v359 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v328 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
										v361 = (cx.fp as u64).wrapping_add(19712);
										core::ptr::copy((v328 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
										v363 = (cx.fp as u64).wrapping_add(22784);
										core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
										v365 = (((v331 as u64)) as *const u32).read_unaligned();
										v366 = (((v333 as u64)) as *const u32).read_unaligned();
										v372 = add_r(splat(v365 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v366 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
										v373 = (cx.fp as u64).wrapping_add(25600);
										v374 = (words2(v372)[first(&v253) & 7] as u32);
										ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v48, v374);
										v376 = (cx.fp as u64).wrapping_add(61440);
										core::ptr::copy((v376 as u64) as *const u8, (v373 as u64) as *mut u8, 88);
										core::ptr::copy((v373 as u64) as *const u8, (v363 as u64) as *mut u8, 88);
										v379 = i7e324393c8b30c59(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v253, v46, v56, v243);
										v380 = (v60 > 16u32);
										if v380 {
											v383 = (cx.fp as u64).wrapping_add(22792);
											v384 = (((v383 as u64)) as *const i64).read_unaligned();
											v385 = (((v363 as u64)) as *const i64).read_unaligned();
											v387 = bsl_r(v253, splat(if ((v384 >= v385)) { u32::MAX } else { 0 }), splat(if v380 { u32::MAX } else { 0 }));
											v390 = v387;
											break 'b61;
										} else {
											v390 = splat(if v380 { u32::MAX } else { 0 });
											break 'b61;
										}
									}
									'b73: {
										v391 = v390;
										v392 = and_r(v253, v391);
										v393 = (cx.fp as u64).wrapping_add(22792);
										v394 = (((base_on(&v392, (v393 as u64)) as u64)) as *const i64).read_unaligned();
										v395 = (v394 as u64);
										v396 = (((base_on(&v392, (v363 as u64)) as u64)) as *const i64).read_unaligned();
										v401 = and_r(v390, splat(if ((v395.wrapping_sub(((v396 as u64))) >= 262144u64)) { u32::MAX } else { 0 }));
										v402 = and_r(v253, v401);
										v403 = any(&v402);
										if v403 {
											'b77: {
												v405 = (cx.fp as u64).wrapping_add(29184);
												core::ptr::write_bytes((v405 as u64) as *mut u8, 0, 12);
												(((v405 as u64)) as *mut u32).write_unaligned(1u32);
												v408 = (cx.fp as u64).wrapping_add(29188);
												(((v408 as u64)) as *mut u32).write_unaligned(3u32);
												v410 = (cx.fp as u64).wrapping_add(29192);
												(((v410 as u64)) as *mut u32).write_unaligned(4u32);
												v412 = (cx.fp as u64).wrapping_add(29696);
												core::ptr::write_bytes((v412 as u64) as *mut u8, 0, 12);
												(((v412 as u64)) as *mut u32).write_unaligned(3u32);
												v415 = (cx.fp as u64).wrapping_add(29700);
												(((v415 as u64)) as *mut u32).write_unaligned(4u32);
												v417 = (cx.fp as u64).wrapping_add(29704);
												(((v417 as u64)) as *mut u32).write_unaligned(6u32);
												core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
												v420 = (((v331 as u64)) as *const u32).read_unaligned();
												v421 = (((v333 as u64)) as *const u32).read_unaligned();
												v427 = add_r(splat(v420 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v421 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32)));
												v428 = (cx.fp as u64).wrapping_add(40448);
												v429 = (words2(v243)[first(&v402) & 7] as u32);
												v430 = (words2(v427)[first(&v402) & 7] as u32);
												if37053c55681e781(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, a0, v429, 0u32, v60, v430);
												v432 = (cx.fp as u64).wrapping_add(80896);
												core::ptr::copy((v432 as u64) as *const u8, (v428 as u64) as *mut u8, 88);
												v434 = (cx.fp as u64).wrapping_add(32512);
												i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v428, 4294967295u32);
												v436 = (cx.fp as u64).wrapping_add(73216);
												core::ptr::copy((v436 as u64) as *const u8, (v434 as u64) as *mut u8, 248);
												v438 = (cx.fp as u64).wrapping_add(30464);
												ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v402, v434);
												v440 = (cx.fp as u64).wrapping_add(70656);
												core::ptr::copy((v440 as u64) as *const u8, (v438 as u64) as *mut u8, 64);
												v442 = (cx.fp as u64).wrapping_add(57856);
												core::ptr::copy((v438 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
												v444 = (((v442 as u64)) as *const u32).read_unaligned();
												if ((v444 == 0u32)) {
													v463 = 0u64;
													break 'b77;
												} else {
													v456 = (cx.fp as u64).wrapping_add(57904);
													v457 = (((v456 as u64)) as *const u64).read_unaligned();
													v458 = (cx.fp as u64).wrapping_add(57912);
													v459 = (((v458 as u64)) as *const u64).read_unaligned();
													v461 = 8u64.wrapping_mul(v457.wrapping_add(v459));
													v463 = v461;
													break 'b77;
												}
											}
											'b86: {
												v464 = v463.wrapping_add(128u64);
												v465 = cne_r(v379, splat(0u32 as u32));
												v466 = v465;
												v467 = and_r(v402, v466);
												v468 = any(&v467);
												if v468 {
													v470 = (words2(v243)[first(&v467) & 7] as u32);
													v471 = i9e3371a8d9c55e09(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v467, a0, v470, v60);
													v472 = bsl_r(v467, splat(if v471 { u32::MAX } else { 0 }), v465);
													v475 = v472;
													break 'b86;
												} else {
													v475 = v465;
													break 'b86;
												}
											}
											(v477, v478, v479, v480) = (v402, splat(0u32 as u32), splat64(v464 as u64), splat(3u32 as u32));
											'l89: loop {
												'b95: {
													v481 = any(&v477);
													if v481 {
														v488 = clt_r(v478, splat(3u32 as u32));
														v489 = and_r(v477, v488);
														v490 = any(&v489);
														if v490 {
															'b101: {
																v493 = cgt_r(v478, splat(0u32 as u32));
																v495 = and_r(v493, ceq_r(v379, splat(0u32 as u32)));
																v496 = ceq_r(v478, splat(1u32 as u32));
																v501 = orr_r(v495, and_r(and_r(v496, cne_r(v379, splat(2u32 as u32))), v475));
																v502 = and_r(v489, v501);
																v503 = bic_r(v489, v502);
																v504 = bic_r(v503, v244);
																v505 = any(&v504);
																if v505 {
																	v509 = mul64(cat_w(v478, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v511 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v504, v478), 4);
																	(v519, v520, v521) = (v504, v511, splat64(0u64 as u64));
																	'l100: loop {
																		'b112: {
																			v522 = any(&v519);
																			if v522 {
																				v532 = ld_u32((0u64.wrapping_add((v412 as u64))) as *const u8, ix_on(v519, v478), 4);
																				v534 = clt_r(v520, v532);
																				v535 = and_r(v519, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b118: {
																						core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																						v540 = (((v331 as u64)) as *const u32).read_unaligned();
																						v541 = (((v333 as u64)) as *const u32).read_unaligned();
																						v547 = add_r(splat(v540 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v541 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v520), splat(128u32 as u32)));
																						v548 = (cx.fp as u64).wrapping_add(54272);
																						v549 = (words2(v243)[first(&v535) & 7] as u32);
																						v550 = (words2(v520)[first(&v535) & 7] as u32);
																						v551 = (words2(v547)[first(&v535) & 7] as u32);
																						if37053c55681e781(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, a0, v549, v550, v60, v551);
																						core::ptr::copy((v432 as u64) as *const u8, (v548 as u64) as *mut u8, 88);
																						v554 = (cx.fp as u64).wrapping_add(46336);
																						i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v548, 4294967295u32);
																						core::ptr::copy((v436 as u64) as *const u8, (v554 as u64) as *mut u8, 248);
																						v557 = (cx.fp as u64).wrapping_add(44288);
																						ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v535, v554);
																						core::ptr::copy((v440 as u64) as *const u8, (v557 as u64) as *mut u8, 64);
																						core::ptr::copy((v557 as u64) as *const u8, (v442 as u64) as *mut u8, 64);
																						v561 = (((v442 as u64)) as *const u32).read_unaligned();
																						if ((v561 == 0u32)) {
																							v573 = 0u64;
																							break 'b118;
																						} else {
																							v566 = (cx.fp as u64).wrapping_add(57904);
																							v567 = (((v566 as u64)) as *const u64).read_unaligned();
																							v568 = (cx.fp as u64).wrapping_add(57912);
																							v569 = (((v568 as u64)) as *const u64).read_unaligned();
																							v571 = 8u64.wrapping_mul(v567.wrapping_add(v569));
																							v573 = v571;
																							break 'b118;
																						}
																					}
																					v576 = bsl_w(v535, add64(v521, splat64(v573.wrapping_add(128u64) as u64)), v521);
																					v577 = bic_r(v535, v244);
																					v578 = any(&v577);
																					if v578 {
																						v581 = bsl_r(v577, add_r(v520, splat(1u32 as u32)), v520);
																						(v519, v520, v521) = (v577, v581, v576);
																						continue 'l100;
																					} else {
																						v524 = v576;
																						break 'b112;
																					}
																				} else {
																					v524 = v521;
																					break 'b112;
																				}
																			} else {
																				v524 = v521;
																				break 'b112;
																			}
																		}
																		v526 = lt64(v524, v479);
																		v527 = and_r(v504, v526);
																		v528 = bsl_w(v527, v524, v479);
																		v529 = bsl_r(v527, v478, v480);
																		(v514, v515) = (v528, v529);
																		break 'b101;
																	}
																} else {
																	(v514, v515) = (v479, v480);
																	break 'b101;
																}
															}
															v516 = bic_r(v489, v244);
															v517 = any(&v516);
															if v517 {
																v585 = bsl_r(v516, add_r(v478, splat(1u32 as u32)), v478);
																(v477, v478, v479, v480) = (v516, v585, v514, v515);
																continue 'l89;
															} else {
																v483 = v515;
																break 'b95;
															}
														} else {
															v483 = v480;
															break 'b95;
														}
													} else {
														v483 = v480;
														break 'b95;
													}
												}
												v484 = bic_r(v402, v244);
												v485 = any(&v484);
												if v485 {
													core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
													v589 = (((v331 as u64)) as *const u32).read_unaligned();
													v590 = (((v333 as u64)) as *const u32).read_unaligned();
													v597 = add_r(add_r(splat(v589 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v590 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(88u32 as u32));
													v600 = ld_u32((0u64.wrapping_add((v48 as u64))) as *const u8, ix_on(v484, v597), 1);
													v601 = cne_r(v600, splat(0u32 as u32));
													v602 = clt_r(v483, splat(3u32 as u32));
													v603 = ceq_r(v483, splat(1u32 as u32));
													v609 = and_r(v602, ceq_r(and_r(and_r(v603, cne_r(v379, splat(2u32 as u32))), v601), R([vdupq_n_u32(0); 2])));
													v610 = and_r(v484, v609);
													v611 = any(&v610);
													if v611 {
														'b113: {
															v614 = (cx.fp as u64).wrapping_add(43776);
															v617 = add64(splat64(v405 as u64), mul64(cat_w(v483, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v618 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
															v620 = (((v331 as u64)) as *const u32).read_unaligned();
															v621 = (((v333 as u64)) as *const u32).read_unaligned();
															v628 = (words2(add_r(splat(v620 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v621 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v618), splat(128u32 as u32))))[first(&v610) & 7] as u32);
															ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v48, v628);
															core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
															i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v341, 4294967295u32);
															core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
															ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v610, v346);
															core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
															v636 = (cx.fp as u64).wrapping_add(45824);
															core::ptr::copy((v354 as u64) as *const u8, (v636 as u64) as *mut u8, 64);
															core::ptr::copy((v636 as u64) as *const u8, (v614 as u64) as *mut u8, 64);
															v639 = (cx.fp as u64).wrapping_add(47872);
															v640 = v603;
															v641 = bic_r(v610, v640);
															v642 = any(&v641);
															if v642 {
																v645 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v641, v483), 4);
																v646 = add_r(v645, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v329 as u64) as *mut u8, 104);
																v648 = (((v331 as u64)) as *const u32).read_unaligned();
																v649 = (((v333 as u64)) as *const u32).read_unaligned();
																v656 = (words2(add_r(splat(v648 as u32), mul_r(add_r(mul_r(add_r(mul_r(v243, splat(v649 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v646), splat(128u32 as u32))))[first(&v641) & 7] as u32);
																ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v48, v656);
																core::ptr::copy((v344 as u64) as *const u8, (v341 as u64) as *mut u8, 88);
																i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v341, 4294967295u32);
																core::ptr::copy((v348 as u64) as *const u8, (v346 as u64) as *mut u8, 248);
																ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v641, v346);
																core::ptr::copy((v352 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
																v664 = (cx.fp as u64).wrapping_add(49920);
																core::ptr::copy((v354 as u64) as *const u8, (v664 as u64) as *mut u8, 64);
																v666 = bsl_w(v641, splat64(v664 as u64), splat64(v614 as u64));
																v669 = v666;
																break 'b113;
															} else {
																v669 = splat64(v614 as u64);
																break 'b113;
															}
														}
														{ let f = l64(v669); core::ptr::copy(f[first(&v610) & 7] as *const u8, (v639 as u64) as *mut u8, 64); }
														v672 = (words2(cne_r(v483, splat(1u32 as u32)))[first(&v610) & 7] != 0);
														v673 = i79df92b50b68b8f1(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v614, v639, v672);
														v674 = i79df92b50b68b8f1(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v610, v328, v328, false);
														if ((v673 < v674)) {
															core::ptr::copy((v614 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															core::ptr::copy((v639 as u64) as *const u8, (v361 as u64) as *mut u8, 64);
															v680 = bsl_r(v610, bsl_r(v641, splat(18u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v682 = ceq_r(v483, splat(0u32 as u32));
															v683 = bic_r(v610, v682);
															v685 = bsl_r(v610, bsl_r(v683, splat(1u32 as u32), splat(0u32 as u32)), splat(0u32 as u32));
															v686 = ld_u32((0u64.wrapping_add((v405 as u64))) as *const u8, ix_on(v610, v483), 4);
															v687 = bsl_r(v610, v686, splat(0u32 as u32));
															v688 = ld_u32(base_on(&v641, 0u64.wrapping_add((v405 as u64))), ix_on(v641, v483), 4);
															v691 = bsl_r(v610, bsl_r(v641, add_r(v688, splat(1u32 as u32)), splat(0u32 as u32)), splat(0u32 as u32));
															(v448, v449, v450, v451) = (v680, v685, v687, v691);
															break 'b73;
														} else {
															(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b73;
														}
													} else {
														(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b73;
													}
												} else {
													(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b73;
												}
											}
										} else {
											(v448, v449, v450, v451) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b73;
										}
									}
									v452 = bic_r(v253, v244);
									v453 = any(&v452);
									if v453 {
										v694 = add_r(v258, splat(0u32 as u32));
										{ let i = words2(v694); stj_u32(v452, v448, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v698 = add_r(v258, splat(4u32 as u32));
										{ let i = words2(v698); stj_u32(v452, v449, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v703 = (words2(add_r(v258, splat(8u32 as u32)))[first(&v452) & 7] as u32);
										v704 = (words2(v243)[first(&v452) & 7] as u32);
										v705 = (words2(v450)[first(&v452) & 7] as u32);
										v706 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v452, a1, v47, v703, v359, 0u32, v704, v705, 0u32, a2);
										v708 = ceq_r(v706, R([vdupq_n_u32(0); 2]));
										v709 = and_r(v452, v708);
										v710 = orr_r(v244, v709);
										v711 = bic_r(v452, v710);
										v712 = any(&v711);
										if v712 {
											'b90: {
												v715 = cne_r(v448, splat(0u32 as u32));
												v716 = v715;
												v717 = and_r(v711, v716);
												v718 = any(&v717);
												if v718 {
													v722 = (words2(add_r(v258, splat(72u32 as u32)))[first(&v717) & 7] as u32);
													v723 = (words2(v243)[first(&v717) & 7] as u32);
													v724 = (words2(v451)[first(&v717) & 7] as u32);
													v725 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v717, a1, v47, v722, v361, 0u32, v723, v724, 0u32, a2);
													v727 = bsl_r(v717, ceq_r(v725, R([vdupq_n_u32(0); 2])), v715);
													v730 = v727;
													break 'b90;
												} else {
													v730 = v715;
													break 'b90;
												}
											}
											v731 = v730;
											v732 = and_r(v711, v731);
											v733 = orr_r(v710, v732);
											v324 = v733;
											break 'b52;
										} else {
											v324 = v710;
											break 'b52;
										}
									} else {
										v324 = v244;
										break 'b52;
									}
								} else {
									v324 = v244;
									break 'b52;
								}
							}
						}
						v325 = bic_r(v253, v324);
						v326 = any(&v325);
						if v326 {
							v736 = bsl_r(v325, add_r(v243, splat(1u32 as u32)), v243);
							(v242, v243, v244) = (v325, v736, v324);
							continue 'l12;
						} else {
							v247 = v324;
							break 'b29;
						}
					} else {
						v247 = v244;
						break 'b29;
					}
				} else {
					v247 = v244;
					break 'b29;
				}
			}
			v248 = bic_r(v9, v247);
			v249 = any(&v248);
			if v249 {
				(v741, v742, v743) = (v248, splat(0u32 as u32), v247);
				'l45: loop {
					v744 = any(&v741);
					if v744 {
						v747 = clt_r(v742, splat(v52 as u32));
						v748 = and_r(v741, v747);
						v749 = any(&v748);
						if v749 {
							'b76: {
								v753 = add_r(splat(v148 as u32), mul_r(v742, splat(200u32 as u32)));
								v754 = add_r(v753, splat(8u32 as u32));
								v755 = (cx.fp as u64).wrapping_add(57856);
								core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
								v757 = (cx.fp as u64).wrapping_add(57904);
								v758 = (((v757 as u64)) as *const u32).read_unaligned();
								v759 = mul_r(splat(2u32 as u32), v742);
								v762 = add_r(splat(v758 as u32), mul_r(add_r(v759, splat(0u32 as u32)), splat(128u32 as u32)));
								v763 = (cx.fp as u64).wrapping_add(68352);
								v764 = (words2(v762)[first(&v748) & 7] as u32);
								ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v48, v764);
								v766 = (cx.fp as u64).wrapping_add(76800);
								core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
								v768 = (cx.fp as u64).wrapping_add(60416);
								i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v763, 4294967295u32);
								v770 = (cx.fp as u64).wrapping_add(88576);
								core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
								v772 = (cx.fp as u64).wrapping_add(58368);
								ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v748, v768);
								v774 = (cx.fp as u64).wrapping_add(86016);
								core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
								v776 = (cx.fp as u64).wrapping_add(71168);
								core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
								v778 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v776 as u64) as *const u8, (v778 as u64) as *mut u8, 64);
								v780 = (words2(v754)[first(&v748) & 7] as u32);
								v781 = (words2(v742)[first(&v748) & 7] as u32);
								v782 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v748, a1, v47, v780, v778, 1u32, v781, 0u32, 0u32, a2);
								v784 = ceq_r(v782, R([vdupq_n_u32(0); 2]));
								v785 = and_r(v748, v784);
								v786 = orr_r(v743, v785);
								v787 = bic_r(v748, v786);
								v788 = any(&v787);
								if v788 {
									v791 = add_r(v753, splat(72u32 as u32));
									core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
									v793 = (((v757 as u64)) as *const u32).read_unaligned();
									v797 = (words2(add_r(splat(v793 as u32), mul_r(add_r(v759, splat(1u32 as u32)), splat(128u32 as u32))))[first(&v787) & 7] as u32);
									ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v48, v797);
									core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
									i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v763, 4294967295u32);
									core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
									ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v787, v768);
									core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
									core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
									v805 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v776 as u64) as *const u8, (v805 as u64) as *mut u8, 64);
									v807 = (words2(v791)[first(&v787) & 7] as u32);
									v808 = (words2(v742)[first(&v787) & 7] as u32);
									v809 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v787, a1, v47, v807, v805, 1u32, v808, 1u32, 0u32, a2);
									v811 = ceq_r(v809, R([vdupq_n_u32(0); 2]));
									v812 = and_r(v787, v811);
									v813 = orr_r(v786, v812);
									v814 = bic_r(v787, v813);
									v815 = any(&v814);
									if v815 {
										v822 = add_r(v753, splat(136u32 as u32));
										v824 = add_r(splat(v56.wrapping_add(v62) as u32), v742);
										core::ptr::copy((v47 as u64) as *const u8, (v755 as u64) as *mut u8, 104);
										v826 = (cx.fp as u64).wrapping_add(57896);
										v827 = (((v826 as u64)) as *const u32).read_unaligned();
										v828 = (cx.fp as u64).wrapping_add(57952);
										v829 = (((v828 as u64)) as *const u32).read_unaligned();
										v836 = (words2(add_r(splat(v827 as u32), mul_r(add_r(mul_r(add_r(mul_r(v824, splat(v829 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))))[first(&v814) & 7] as u32);
										ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v48, v836);
										core::ptr::copy((v766 as u64) as *const u8, (v763 as u64) as *mut u8, 88);
										i70e4a8340af1754e(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v763, 4294967295u32);
										core::ptr::copy((v770 as u64) as *const u8, (v768 as u64) as *mut u8, 248);
										ic8fb4803689044fc(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v814, v768);
										core::ptr::copy((v774 as u64) as *const u8, (v772 as u64) as *mut u8, 64);
										core::ptr::copy((v772 as u64) as *const u8, (v776 as u64) as *mut u8, 64);
										v844 = (cx.fp as u64).wrapping_add(17664);
										core::ptr::copy((v776 as u64) as *const u8, (v844 as u64) as *mut u8, 64);
										v846 = (words2(v822)[first(&v814) & 7] as u32);
										v847 = (words2(v824)[first(&v814) & 7] as u32);
										v848 = i641737f8c63912b3(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v814, a1, v47, v846, v844, 0u32, v847, 0u32, 0u32, a2);
										v850 = ceq_r(v848, R([vdupq_n_u32(0); 2]));
										v851 = and_r(v814, v850);
										v852 = orr_r(v813, v851);
										v818 = v852;
										break 'b76;
									} else {
										v818 = v813;
										break 'b76;
									}
								} else {
									v818 = v786;
									break 'b76;
								}
							}
							v819 = bic_r(v748, v818);
							v820 = any(&v819);
							if v820 {
								v856 = bsl_r(v819, add_r(v742, splat(1u32 as u32)), v742);
								(v741, v742, v743) = (v819, v856, v818);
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

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9df1fd8ebf7ed04c(cx: Cx) {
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
	i1dabef0a2e973958(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e150151afce83b4(cx: Cx) {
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
	i22988c7fbd186ef2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e2be5d68ec6bdb3(cx: Cx) {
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
	i12c3c1cb1cfd5b5f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e3371a8d9c55e09(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v34: bool;
	let mut v43: u32;
	let mut v84: u32;
	let mut v28: bool;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v63: u32;
	let mut v66: bool;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: u32;
	let mut v79: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b9: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = any(&v2);
					if v22 {
						'b10: {
							v36 = v21.wrapping_mul(128u32);
							v37 = v19.wrapping_add(256u32);
							v38 = (v37 < a2);
							if v38 {
								v43 = v37;
								break 'b10;
							} else {
								v43 = a2;
								break 'b10;
							}
						}
						if ((v36 < v43)) {
							(v28, v29) = (v20, v21);
							'l17: loop {
								'b22: {
									v30 = splat(if v28 { u32::MAX } else { 0 });
									v31 = bic_r(v2, v30);
									v32 = any(&v31);
									if v32 {
										v48 = (cx.fp as u64).wrapping_add(13312);
										core::ptr::copy((v15 as u64) as *const u8, (v48 as u64) as *mut u8, 104);
										v50 = (cx.fp as u64).wrapping_add(13348);
										v51 = (((v50 as u64)) as *const u32).read_unaligned();
										v52 = (cx.fp as u64).wrapping_add(13400);
										v53 = (((v52 as u64)) as *const u32).read_unaligned();
										v63 = (((v16.wrapping_add(((v51.wrapping_add(a1.wrapping_mul(v53).wrapping_add(v29).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
										v66 = if any(&v31) { ((v63.wrapping_shr(16u32 as u32) != 0u32)) } else { v28 };
										v69 = v66;
										break 'b22;
									} else {
										v69 = v28;
										break 'b22;
									}
								}
								if v22 {
									v71 = v29.wrapping_add(1u32);
									if v22 {
										'b29: {
											v74 = v71.wrapping_mul(128u32);
											if v38 {
												v79 = v37;
												break 'b29;
											} else {
												v79 = a2;
												break 'b29;
											}
										}
										if ((v74 < v79)) {
											(v28, v29) = (v69, v71);
											continue 'l17;
										} else {
											v34 = v69;
											break 'b9;
										}
									} else {
										v34 = v69;
										break 'b9;
									}
								} else {
									v34 = v69;
									break 'b9;
								}
							}
						} else {
							v34 = v20;
							break 'b9;
						}
					} else {
						v34 = v20;
						break 'b9;
					}
				}
				if v22 {
					v84 = v19.wrapping_add(2048u32);
					if v22 {
						if ((v84 < a2)) {
							(v19, v20) = (v84, v34);
							continue 'l3;
						} else {
							v24 = v34;
							break 'b4;
						}
					} else {
						v24 = v34;
						break 'b4;
					}
				} else {
					v24 = v34;
					break 'b4;
				}
			}
		} else {
			v24 = false;
			break 'b4;
		}
	}
	return v24;
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e825af2328fb40c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v17: R<4>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v32: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v61: u32;
	let mut v66: u32;
	let mut v68: u64;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v96: u32;
	v3 = k;
	v13 = and_r(a1, splat(7));
	v14 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v15 = a2.checked_div(8u32).unwrap_or(0);
	(v17, v18) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v19 = if8fed270a270e67e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v17, v18);
			v21 = cge_r(v13, splat(v18 as u32));
			v22 = and_r(v3, v21);
			v24 = bsl_w(v22, add64(v17, v19), v17);
			v25 = any(&v3);
			if v25 {
				v32 = v18.wrapping_shl(1u32 as u32);
				if v25 {
					if ((v32 < 8u32)) {
						(v17, v18) = (v24, v32);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v28 = ceq_r(v13, splat(7u32 as u32));
			v29 = and_r(v3, v28);
			v30 = any(&v29);
			if v30 {
				v40 = mul_r(splat(2u32 as u32), v14);
				v43 = add64(splat64(a3 as u64), mul64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v40); stj_u32(v29, (lo::<2, 4>(v24)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v46 = add_r(v40, splat(1u32 as u32));
				v49 = add64(splat64(a3 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v46); stj_u32(v29, (lo::<2, 4>(shr64(v24, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v15)) {
				(v58, v59, v60) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v61 = 2u32.wrapping_mul(v58);
					v66 = (((a3.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v68 = ((v66 as u64)).wrapping_shl(32u64 as u32);
					v72 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v74 = (v68 | ((v72 as u64)));
					v76 = clt_r(splat(v58 as u32), v14);
					v77 = bic_r(v3, v76);
					v79 = add64(v59, bsl_w(v77, splat64(0u64 as u64), splat64(v74 as u64)));
					v80 = v60.wrapping_add(v74);
					if v25 {
						v96 = v58.wrapping_add(1u32);
						if v25 {
							if ((v96 < v15)) {
								(v58, v59, v60) = (v96, v79, v80);
								continue 'l14;
							} else {
								(v82, v83) = (v79, v80);
								break 'b15;
							}
						} else {
							(v82, v83) = (v79, v80);
							break 'b15;
						}
					} else {
						(v82, v83) = (v79, v80);
						break 'b15;
					}
				}
			} else {
				(v82, v83) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v85 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words2(iota(0)); stj_u64(v3, sub64(add64(v82, v24), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v89 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(v83 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v91 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e844c970d0c798b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v145: R<2>;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v142: R<2>;
	let mut v169: R<2>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v25 = false;
	v26 = a3.wrapping_add(40u32);
	v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	v35 = v26.wrapping_add(24u32);
	v38 = (((v35 & ((!7u32)))) as i64);
	v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
	v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
	v49 = (((v48 as u64)) as *const u32).read_unaligned();
	(v51, v52, v53, v54) = (v4, splat(v49 as u32), splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v62, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v66 = (v30 as u64);
				v67 = shl64(v65, (v66 as u32) % 64);
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 2]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(splat(v30 as u32), v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<2, 4>(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(splat(v30 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
					(v91, v92, v93, v94) = (v79, splat(0u32 as u32), v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(v92, splat(v34 as u32));
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v109 = add_r(splat(v45 as u32), mul_r(v92, splat(776u32 as u32)));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i1b4716cfa58cd525(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 2])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v142 = bsl_r(v125, add_r(v92, splat(1u32 as u32)), v92);
										(v91, v92, v93, v94) = (v125, v142, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v145 = add_r(v52, splat(1u32 as u32));
								(((v48 as u64)) as *mut u32).write_unaligned((words2(v145)[last(&v99)] as u32));
								v149 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
								v150 = R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-2))));
								v154 = shl64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v150, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), (v66 as u32) % 64);
								v156 = cat_w(and_r(v145, splat(3)), R([vdupq_n_u32(0); 2]));
								(((v149 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(add64(v154, mul64(v156, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(splat(v30 as u32), v150), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))))[last(&v99)] as u32));
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v169 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
							(v51, v52, v53, v54) = (v99, v169, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v174 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v175.wrapping_add(a4));
				v178 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v181 = v178;
				break 'b12;
			} else {
				v181 = v58;
				break 'b12;
			}
		}
		return v181;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9e88467719bc5898(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `probe_built`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9eb6a49e5c1304fd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v28: R<4>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v35: R<4>;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v14 = ceq_r(a3, splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i17c1611ffdb7ad6e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v15, a0, a1, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v23 = bic_r(v2, v21);
		v24 = any(&v23);
		if v24 {
			(v30, v31, v32) = (v23, a1, splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v33 = any(&v30);
					if v33 {
						v38 = cne_r(v31, splat(4294967295u32 as u32));
						v39 = and_r(v30, v38);
						v40 = any(&v39);
						if v40 {
							'b15: {
								v43 = fla((cx.fp as u64).wrapping_add(7168), 80);
								v44 = fla((cx.fp as u64).wrapping_add(9728), 80);
								v45 = (l64(a0)[first(&v39) & 7] as u64);
								v47 = eq64(a0, splat64(v45 as u64));
								v48 = bic_r(v39, v47);
								v49 = any(&v48);
								if v49 {
									idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v39, a0, v31);
									v53 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v39, 80);
									break 'b15;
								} else {
									i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v39, v45, v31);
									v57 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v39, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v39, 80);
								v62 = bsl_w(v39, add64(v32, splat64(1u64 as u64)), v32);
								v63 = i0782f6d7c3f93df2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v39, v43, a2, a3);
								v65 = ceq_r(v63, R([vdupq_n_u32(0); 2]));
								v66 = and_r(v39, v65);
								v67 = any(&v66);
								if v67 {
									v69 = fla((cx.fp as u64).wrapping_add(7216), 80);
									v70 = ld_u32(((cx.fp as u64).wrapping_add(7216)) as *const u8, iota(0), 80);
									v71 = fla((cx.fp as u64).wrapping_add(7212), 80);
									v72 = ld_u32(((cx.fp as u64).wrapping_add(7212)) as *const u8, iota(0), 80);
									v74 = cat_w(sub_r(v70, v72), R([vdupq_n_u32(0); 2]));
									v75 = lda_u64(a4, v66);
									sta_u64(a4, v66, add64(v75, v74));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v80 = fla((cx.fp as u64).wrapping_add(7220), 80);
							v81 = ld_u32(((cx.fp as u64).wrapping_add(7220)) as *const u8, iota(0), 80);
							v82 = bsl_r(v39, v81, v31);
							v83 = bic_r(v39, v21);
							(v30, v31, v32) = (v83, v82, v62);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v35 = bsl_w(v23, v32, v22);
				v28 = v35;
				break 'b7;
			}
		} else {
			v28 = v22;
			break 'b7;
		}
	}
	return v28;
}

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9ef34fed0b4de3a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_encruns`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9f2ca1dd789f30e7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v171: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v29 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v30 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v36 = (l64(v31)[first(&v1) & 7] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			i7efce79ee6df0477(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			ib7ffbb64bf7c8795(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v36, v34, 0u32, 0u32);
			v47 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((cx.fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((cx.fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 2])));
			v94 = lda_u32(v54, v67);
			sta_u32(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((cx.fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((cx.fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v132, a0, v30, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = idbcdedb253cad107(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v152, a0, v30, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v187 = bsl_r(v183, add_r(v145, splat(1u32 as u32)), v145);
						(v144, v145, v146, v147) = (v183, v187, v182, v181);
						continue 'l12;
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
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9f380fe612aa03c8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v34: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v17 = i86aee3a23422a51a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v19, v20, v21, v22, v23, v24, v25, v26, v27, v28) = (v3, v17, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v14 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v19);
			if v29 {
				v38 = cne_r(v20, splat(4294967295u32 as u32));
				v39 = and_r(v19, v38);
				v40 = any(&v39);
				if v40 {
					'b11: {
						v43 = i6617463adf54605e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a0, v20);
						v44 = bsl_w(v39, v43, v21);
						v45 = id3896f58612c2134(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a0, v20);
						v46 = bsl_w(v39, v45, v22);
						v47 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v23);
						v48 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v39, a0, v16, v20);
						v49 = fla((cx.fp as u64).wrapping_add(17152), 80);
						i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v39, a0, v48);
						v51 = fla((cx.fp as u64).wrapping_add(29184), 80);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v39, 80);
						v53 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v39, v49, v20, splat(4u32 as u32));
						v54 = i2771717c9633c105(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a1, v53);
						v55 = v54;
						v56 = and_r(v39, v55);
						v57 = bic_r(v39, v56);
						v58 = bic_r(v57, v24);
						v59 = any(&v58);
						if v59 {
							v62 = i2f7cc7b86511c3ff(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a0, v16, v20);
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a0, v62);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v58, 80);
							v65 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v49, v20, splat(5u32 as u32));
							v66 = i51f9ed9cd25605f1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v58, a0, a2, a3, v44, v46);
							v67 = i8e396bb75031bb60(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v58, a1, v65, v66);
							v69 = ceq_r(v67, splat(4294967295u32 as u32));
							v70 = and_r(v58, v69);
							v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v25);
							v72 = orr_r(v24, v70);
							v73 = bic_r(v58, v56);
							v74 = bic_r(v73, v72);
							v75 = any(&v74);
							if v75 {
								v86 = i6d25275fa9e8c380(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v74, a0, a2, a3, v44, v46, (0i64 as i64));
								v88 = ceq_r(v86, splat(4294967295u32 as u32));
								v89 = and_r(v74, v88);
								v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v71);
								v91 = orr_r(v72, v89);
								v92 = bic_r(v74, v56);
								v93 = bic_r(v92, v91);
								v94 = any(&v93);
								if v94 {
									v97 = cat_w(v86, R([vdupq_n_u32(0); 2]));
									v98 = fla((cx.fp as u64).wrapping_add(9728), 8);
									v99 = i11632f8288114900(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v93, splat64(a0 as u64), a2, v97, v98);
									v101 = cne_r(v99, splat(1u32 as u32));
									v102 = and_r(v93, v101);
									v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v90);
									v104 = orr_r(v91, v102);
									v105 = bic_r(v93, v56);
									v106 = bic_r(v105, v104);
									v107 = v26;
									v108 = and_r(v106, v107);
									v109 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v112 = and_r(v26, ne64(v27, v109));
									v113 = and_r(v106, v112);
									v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v103);
									v115 = orr_r(v104, v113);
									v116 = bic_r(v106, v56);
									v117 = bic_r(v116, v115);
									v118 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v28);
									v119 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v26);
									v120 = ld64n((cx.fp as u64).wrapping_add(9728) as u64);
									v121 = bsl_w(v117, v120, v27);
									(v78, v79, v80, v81, v82) = (v115, v114, v119, v121, v118);
									break 'b11;
								} else {
									(v78, v79, v80, v81, v82) = (v91, v90, v26, v27, v28);
									break 'b11;
								}
							} else {
								(v78, v79, v80, v81, v82) = (v72, v71, v26, v27, v28);
								break 'b11;
							}
						} else {
							(v78, v79, v80, v81, v82) = (v24, v25, v26, v27, v28);
							break 'b11;
						}
					}
					v83 = bic_r(v39, v78);
					v84 = any(&v83);
					if v84 {
						v124 = i0537c604df40d800(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, a0, a2, a3, v47, v44, v46);
						v125 = bsl_r(v83, v124, v20);
						(v19, v20, v21, v22, v23, v24, v25, v26, v27, v28) = (v83, v125, v44, v46, v47, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v31, v32, v33) = (v78, v82, v79);
						break 'b6;
					}
				} else {
					(v31, v32, v33) = (v24, v28, v25);
					break 'b6;
				}
			} else {
				(v31, v32, v33) = (v24, v28, v25);
				break 'b6;
			}
		}
		v34 = bic_r(v3, v31);
		return bsl_r(v34, v32, v33);
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9f61f3e56a66c04b(cx: Cx) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i534cf8be5e7b8e46(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_mark_groups`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9fc29990a29c2703(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v209: u32;
	let mut v67: u32;
	let mut v113: u32;
	let mut v82: u32;
	let mut v203: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v109: u32;
	let mut v117: u32;
	let mut v91: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b11: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v53 = any(&v1);
						if v53 {
							if ((0u32 < v44)) {
								(v58, v59, v60) = (0u32, 0u32, 0u32);
								'l14: loop {
									'b26: {
										v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v67 == 6u32)) {
											v82 = 1u32;
											break 'b26;
										} else {
											v82 = v59;
											break 'b26;
										}
									}
									'b35: {
										if ((v67 == 1u32)) {
											v86 = (v60 | 1u32.wrapping_shl(v58 as u32));
											v89 = v86;
											break 'b35;
										} else {
											v89 = v60;
											break 'b35;
										}
									}
									if v53 {
										v91 = v58.wrapping_add(1u32);
										if v53 {
											if ((v91 < v44)) {
												(v58, v59, v60) = (v91, v82, v89);
												continue 'l14;
											} else {
												(v70, v71) = (v82, v89);
												break 'b11;
											}
										} else {
											(v70, v71) = (v82, v89);
											break 'b11;
										}
									} else {
										(v70, v71) = (v82, v89);
										break 'b11;
									}
								}
							} else {
								(v70, v71) = (0u32, 0u32);
								break 'b11;
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b11;
						}
					}
					'b23: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v109 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v109 < 8u32)) {
												v117 = v109;
												break 'b40;
											} else {
												v117 = 8u32;
												break 'b40;
											}
										}
										if v53 {
											if ((1u32 <= v117)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l49: loop {
													'b54: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v113 = v121;
																	break 'b23;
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
													'b61: {
														if v53 {
															'b64: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i9142c88d66435df9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i70efa533518135c0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i9142c88d66435df9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b64;
																					} else {
																						v184 = v121;
																						break 'b64;
																					}
																				} else {
																					v184 = v121;
																					break 'b64;
																				}
																			} else {
																				v184 = v121;
																				break 'b64;
																			}
																		} else {
																			v184 = v121;
																			break 'b64;
																		}
																	} else {
																		v184 = v121;
																		break 'b64;
																	}
																} else {
																	v184 = v121;
																	break 'b64;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b61;
														} else {
															(v155, v156) = (v119, v121);
															break 'b61;
														}
													}
													if v53 {
														v194 = v120.wrapping_add(1u32);
														if v53 {
															if ((v194 <= v117)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l49;
															} else {
																v113 = v156;
																break 'b23;
															}
														} else {
															v113 = v156;
															break 'b23;
														}
													} else {
														v113 = v156;
														break 'b23;
													}
												}
											} else {
												v113 = 0u32;
												break 'b23;
											}
										} else {
											v113 = 0u32;
											break 'b23;
										}
									} else {
										v113 = 0u32;
										break 'b23;
									}
								} else {
									v113 = 0u32;
									break 'b23;
								}
							} else {
								v113 = 0u32;
								break 'b23;
							}
						} else {
							v113 = 0u32;
							break 'b23;
						}
					}
					if v53 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v113.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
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

/// `ch_fn_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia02dde179b7d1625(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, splat(0u32 as u32), splat(v10 as u32), v4);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, splat(91u32 as u32));
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v44 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v27));
								v48 = lda_u32(add64(a0, cat_w(add_r(v44, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
								v49 = cne_r(v48, splat(0u32 as u32));
								v52 = and_r(v49, eq64(cat_w(v48, R([vdupq_n_u32(0); 2])), a1));
								v53 = v52;
								v54 = and_r(v39, v53);
								v55 = any(&v54);
								if v55 {
									v61 = lda_u32(add64(a0, cat_w(add_r(v44, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v54);
									v65 = bsl_r(v54, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v61.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), a2), v52);
									v68 = v65;
									break 'b12;
								} else {
									v68 = v52;
									break 'b12;
								}
							}
							v69 = v68;
							v70 = and_r(v39, v69);
							v71 = bsl_r(v70, v27, v28);
							v72 = orr_r(v29, v70);
							v73 = bic_r(v39, v72);
							v74 = any(&v73);
							if v74 {
								v77 = bsl_r(v73, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v73, v77, v71, v72);
								continue 'l3;
							} else {
								(v32, v33) = (v72, v71);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = if23779559998d3bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `state_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia0709ce7e42d05a6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	sta_u64(a3, v1, splat64(0u64 as u64));
	v11 = add64(a3, splat64(8u64 as u64));
	sta_u64(v11, v1, splat64(0u64 as u64));
	v13 = add64(a3, splat64(16u64 as u64));
	sta_u64(v13, v1, splat64(0u64 as u64));
	(v16, v17, v18) = (v1, a1, v8);
	'l1: loop {
		v19 = any(&v16);
		if v19 {
			v22 = cne_r(v17, splat(4294967295u32 as u32));
			v23 = and_r(v16, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v27 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v28 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v29 = (l64(a0)[first(&v23) & 7] as u64);
					v31 = eq64(a0, splat64(v29 as u64));
					v32 = bic_r(v23, v31);
					v33 = any(&v32);
					if v33 {
						idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, a0, v17);
						v37 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v23, 80);
						break 'b8;
					} else {
						i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, v29, v17);
						v41 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v23, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v23, 80);
					v45 = fla((cx.fp as u64).wrapping_add(6720), 80);
					v46 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v48 = ceq_r(v46, R([vdupq_n_u32(0); 2]));
					v49 = and_r(v23, v48);
					v50 = any(&v49);
					if v50 {
						'b14: {
							v52 = i2a997742ab16df3c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v49, v27, a2, a3);
							v54 = ceq_r(v52, R([vdupq_n_u32(0); 2]));
							v55 = and_r(v49, v54);
							v56 = any(&v55);
							if v56 {
								sta_u64(a3, v55, splat64(0u64 as u64));
								sta_u64(v11, v55, splat64(0u64 as u64));
								sta_u64(v13, v55, splat64(0u64 as u64));
								break 'b14;
							} else {
								break 'b14;
							}
						}
						v70 = orr_r(v18, v49);
						v59 = v70;
						break 'b13;
					} else {
						v59 = v18;
						break 'b13;
					}
				}
				v60 = bic_r(v23, v59);
				v61 = fla((cx.fp as u64).wrapping_add(6708), 80);
				v62 = ld_u32(((cx.fp as u64).wrapping_add(6708)) as *const u8, iota(0), 80);
				v63 = bsl_r(v60, v62, v17);
				(v16, v17, v18) = (v60, v63, v59);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

