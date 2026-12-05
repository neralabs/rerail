//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4ab7faf0932c9c5(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v29: u32;
	let mut v41: i32;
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
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v101: u64;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: u64;
	let mut v126: R<2>;
	let mut v135: R<2>;
	let mut v136: i64;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v162: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: u64;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v229: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v231: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v269: R<2>;
	let mut v271: u64;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v299: R<2>;
	let mut v303: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v523: bool;
	let mut v308: u64;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v354: bool;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v505: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v409: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v417: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v501: R<1>;
	let mut v485: u32;
	let mut v469: R<2>;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v470: R<2>;
	let mut v471: u32;
	let mut v472: R<2>;
	let mut v479: u32;
	let mut v483: R<1>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v491: u32;
	let mut v494: u32;
	v13 = k;
	v29 = 0u32;
	v41 = 0i32;
	v43 = fla((cx.fp as u64).wrapping_add(512), 80);
	v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
	idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
	v49 = a0.wrapping_add(184u64);
	{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 15] as *const u8, (v49 as u64) as *mut u8, 80); }
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
	v53 = a0.wrapping_add(312u64);
	v54 = fla((cx.fp as u64).wrapping_add(564), 80);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
	(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
	v57 = a0.wrapping_add(324u64);
	v58 = fla((cx.fp as u64).wrapping_add(556), 80);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
	v61 = a0.wrapping_add(328u64);
	v62 = fla((cx.fp as u64).wrapping_add(560), 80);
	v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
	v65 = a0.wrapping_add(316u64);
	(((v65 as u64)) as *mut u32).write_unaligned(2u32);
	v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	v69 = ceq_r(v67, v68);
	v70 = v69;
	v71 = bic_r(v13, v70);
	v72 = a0.wrapping_add(300u64);
	v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
	v76 = orr_r(v69, splat(if ((v73 == 0u32)) { u32::MAX } else { 0 }));
	v77 = and_r(v13, v76);
	v78 = bic_r(v13, v77);
	v79 = any(&v78);
	if v79 {
		'b7: {
			v81 = fla((cx.fp as u64).wrapping_add(576), 80);
			v82 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v83 = v82;
			v84 = and_r(v78, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = a0.wrapping_add(280u64);
					v89 = (((v88 as u64)) as *const u64).read_unaligned();
					if ((((((v89.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v100 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v101 = (((v88 as u64)) as *const u64).read_unaligned();
						v109 = lda_u64(add64(v100, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v101.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v84);
						v112 = v109;
						break 'b8;
					} else {
						v112 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v114 = eq64(v112, splat64(0u64 as u64));
				v115 = and_r(v84, v114);
				v116 = orr_r(v77, v115);
				v117 = bic_r(v84, v116);
				v118 = any(&v117);
				if v118 {
					v120 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v122 = lda_u32(add64(v120, splat64(632u64 as u64)), v117);
					(((v65 as u64)) as *mut u32).write_unaligned(3u32);
					v124 = a0.wrapping_add(344u64);
					v126 = v112;
					(((v124 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v126, mul64(splat64(4u64 as u64), add64(cat_w(v122, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v117)] as u64));
					v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v136 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, 0u32);
					v149 = lda_u32(add64(v135, add64(v112, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v136 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v122)), R([vdupq_n_u32(0); 1])))), v117);
					(((v57 as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v117)] as u32));
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					v152 = orr_r(v116, v117);
					v96 = v152;
					break 'b7;
				} else {
					v96 = v116;
					break 'b7;
				}
			} else {
				v96 = v77;
				break 'b7;
			}
		}
		v97 = bic_r(v78, v96);
		v98 = any(&v97);
		if v98 {
			'b15: {
				v155 = i764759dea95e69f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, a1);
				v157 = ceq_r(v155, R([vdupq_n_u32(0); 1]));
				v158 = and_r(v97, v157);
				v159 = any(&v158);
				if v159 {
					v162 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v162);
					v164 = orr_r(v96, v158);
					v167 = v164;
					break 'b15;
				} else {
					v167 = v96;
					break 'b15;
				}
			}
			v168 = bic_r(v97, v167);
			v169 = any(&v168);
			if v169 {
				(v173, v174, v175) = (v168, splat(0u32 as u32), splat(v29 as u32));
				'l18: loop {
					'b23: {
						v176 = any(&v173);
						if v176 {
							'b24: {
								v178 = (((v72 as u64)) as *const u32).read_unaligned();
								v179 = clt_r(v174, splat(v178 as u32));
								v180 = v179;
								v181 = and_r(v173, v180);
								v182 = fla((cx.fp as u64).wrapping_add(568), 80);
								v183 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
								v185 = and_r(v179, clt_r(v174, v183));
								v186 = v185;
								v187 = and_r(v173, v186);
								v188 = any(&v187);
								if v188 {
									v191 = fla((cx.fp as u64).wrapping_add(536), 80);
									v192 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
									v195 = lda_u8(add64(v192, cat_w(v174, R([vdupq_n_u32(0); 1]))), v187);
									v196 = v195;
									v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v204 = bsl_r(v187, and_r((lo::<1, 2>(shrv64(splat64(v198 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v174), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v175);
									v206 = bsl_r(v187, ceq_r(v196, v204), v185);
									(v209, v210) = (v206, v204);
									break 'b24;
								} else {
									(v209, v210) = (v185, v175);
									break 'b24;
								}
							}
							v211 = v209;
							v212 = and_r(v173, v211);
							v213 = any(&v212);
							if v213 {
								v216 = bsl_r(v212, add_r(v174, splat(1u32 as u32)), v174);
								v217 = bic_r(v212, v167);
								(v173, v174, v175) = (v217, v216, v210);
								continue 'l18;
							} else {
								(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b23;
							}
						} else {
							(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v229 = any(&v220);
							if v229 {
								v235 = clt_r(v221, splat(2u32 as u32));
								v236 = v235;
								v237 = and_r(v220, v236);
								v238 = (((base_on(&v237, (v72 as u64)) as u64)) as *const u32).read_unaligned();
								v241 = and_r(v235, clt_r(v174, splat(v238 as u32)));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									'b38: {
										v246 = ceq_r(v221, splat(1u32 as u32));
										v247 = v246;
										v248 = and_r(v242, v247);
										v249 = (((base_on(&v248, (v72 as u64)) as u64)) as *const u32).read_unaligned();
										v251 = and_r(v246, splat(if ((v249 == 1u32)) { u32::MAX } else { 0 }));
										v252 = v251;
										v253 = and_r(v242, v252);
										v254 = fla((cx.fp as u64).wrapping_add(544), 80);
										v255 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
										v257 = and_r(v251, ne64(v255, splat64(0u64 as u64)));
										v258 = v257;
										v259 = and_r(v242, v258);
										v260 = fla((cx.fp as u64).wrapping_add(552), 80);
										v261 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
										v264 = and_r(v257, cne_r(v261, splat(2u32 as u32)));
										v265 = and_r(v242, v264);
										v266 = any(&v265);
										if v266 {
											v269 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v271 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v275 = bsl_r(v265, splat(((((v271.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v222);
											v276 = i4f10e008b9133b24(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v265, v269, v275);
											v278 = ne64(v276, splat64(0u64 as u64));
											v279 = and_r(v265, v278);
											v280 = any(&v279);
											if v280 {
												'b46: {
													v288 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v289 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, splat64(a0 as u64), 0u32);
													v290 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v291 = (l64(v276)[first(&v279) & 15] as u64);
													v293 = eq64(v276, splat64(v291 as u64));
													v294 = bic_r(v279, v293);
													v295 = any(&v294);
													if v295 {
														id2468d2a5bbd3dba(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v276, v289);
														v299 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													} else {
														ief5e380a12260e80(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v291, v289);
														v303 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v279, 8);
												(((v65 as u64)) as *mut u32).write_unaligned(5u32);
												v308 = a0.wrapping_add(336u64);
												v310 = add64(v276, splat64(136u64 as u64));
												v311 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v313 = sub64(v310, v311);
												(((v308 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v313); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v279)] as u32));
												v317 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v317)[last(&v279)] as u32));
												v319 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v320 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												(((v61 as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v279)] as u32));
												v322 = orr_r(v223, v279);
												(v283, v284) = (v322, v275);
												break 'b38;
											} else {
												(v283, v284) = (v223, v275);
												break 'b38;
											}
										} else {
											(v283, v284) = (v223, v222);
											break 'b38;
										}
									}
									'b48: {
										v285 = bic_r(v242, v283);
										v286 = any(&v285);
										if v286 {
											v324 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v285, 80);
											v326 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v327 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v328 = v327;
											v329 = and_r(v285, v328);
											v330 = bic_r(v285, v328);
											v331 = bsl_r(v329, splat(0u32 as u32), v224);
											v332 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v334 = lda_u32(add64(v332, splat64(36u64 as u64)), v330);
											v335 = bsl_r(v330, v334, v331);
											v336 = bsl_r(v285, v335, v225);
											(v348, v349, v350, v351, v352, v353) = (v285, splat(0u32 as u32), v226, v227, v228, v283);
											'l47: loop {
												v354 = any(&v348);
												if v354 {
													v357 = clt_r(v349, v336);
													v358 = and_r(v348, v357);
													v359 = any(&v358);
													if v359 {
														v362 = (words1(v349)[first(&v358) & 15] as u32);
														v363 = iee0eee397814bbec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v358, v43, v362);
														v365 = lda_u32(add64(v363, splat64(0u64 as u64)), v358);
														v367 = lda_u32(add64(v363, splat64(4u64 as u64)), v358);
														v369 = ceq_r(v221, splat(0u32 as u32));
														v370 = and_r(v358, v369);
														v371 = bic_r(v358, v369);
														v372 = ceq_r(v367, splat(2u32 as u32));
														v373 = v372;
														v374 = and_r(v370, v373);
														v375 = (((base_on(&v374, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v379 = bsl_r(v370, and_r(and_r(v372, cge_r(v365, splat(v375 as u32))), splat(1)), v350);
														v380 = ceq_r(v367, splat(0u32 as u32));
														v381 = v380;
														v382 = and_r(v371, v381);
														v383 = (((base_on(&v382, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v387 = bsl_r(v371, and_r(and_r(v380, ceq_r(v365, splat(v383 as u32))), splat(1)), v379);
														v388 = cne_r(v387, R([vdupq_n_u32(0); 1]));
														(v391, v392, v393, v394, v395) = (v358, splat(0u32 as u32), v388, v351, v352);
														'l60: loop {
															'b65: {
																v396 = any(&v391);
																if v396 {
																	v409 = (((v72 as u64)) as *const u32).read_unaligned();
																	v412 = and_r(clt_r(v392, splat(v409 as u32)), v393);
																	v413 = and_r(v391, v412);
																	v414 = any(&v413);
																	if v414 {
																		v417 = add64(v363, splat64(8u64 as u64));
																		v421 = lda_u16(add64(v417, cat_w(mul_r(splat(2u32 as u32), v392), R([vdupq_n_u32(0); 1]))), v413);
																		v423 = bsl_r(v413, v421, v394);
																		v425 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v431 = bsl_r(v413, and_r((lo::<1, 2>(shrv64(splat64(v425 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v395);
																		v433 = bsl_r(v413, ceq_r(v423, v431), v393);
																		v434 = bic_r(v413, v353);
																		v435 = any(&v434);
																		if v435 {
																			v439 = bsl_r(v434, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393, v394, v395) = (v434, v439, v433, v423, v431);
																			continue 'l60;
																		} else {
																			(v398, v399, v400) = (v433, v423, v431);
																			break 'b65;
																		}
																	} else {
																		(v398, v399, v400) = (v393, v394, v395);
																		break 'b65;
																	}
																} else {
																	(v398, v399, v400) = (v393, v394, v395);
																	break 'b65;
																}
															}
															'b72: {
																v401 = bic_r(v358, v353);
																v403 = ceq_r(v398, R([vdupq_n_u32(0); 1]));
																v404 = and_r(v401, v403);
																v405 = bic_r(v401, v404);
																v406 = bic_r(v405, v353);
																v407 = any(&v406);
																if v407 {
																	'b73: {
																		v442 = and_r(v406, v369);
																		v443 = any(&v442);
																		if v443 {
																			(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																			ibcad378aa578fbf4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v442, splat64(a0 as u64), v363);
																			v452 = orr_r(v353, v442);
																			v455 = v452;
																			break 'b73;
																		} else {
																			v455 = v353;
																			break 'b73;
																		}
																	}
																	v456 = bic_r(v406, v404);
																	v457 = bic_r(v456, v455);
																	v458 = any(&v457);
																	if v458 {
																		'b82: {
																			if v458 {
																				v485 = (((v72 as u64)) as *const u32).read_unaligned();
																				if ((0u32 < v485)) {
																					(v462, v463) = (splat64(2611923443488327891u64 as u64), 0u32);
																					'l83: loop {
																						v464 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																						v465 = id0dabcf5dbefb521(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, splat64(a0 as u64), v463);
																						v467 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v464, 0u32, v462, v465);
																						if v458 {
																							v491 = v463.wrapping_add(1u32);
																							if v458 {
																								v494 = (((v72 as u64)) as *const u32).read_unaligned();
																								if ((v491 < v494)) {
																									(v462, v463) = (v467, v491);
																									continue 'l83;
																								} else {
																									v469 = v467;
																									break 'b82;
																								}
																							} else {
																								v469 = v467;
																								break 'b82;
																							}
																						} else {
																							v469 = v467;
																							break 'b82;
																						}
																					}
																				} else {
																					v469 = splat64(2611923443488327891u64 as u64);
																					break 'b82;
																				}
																			} else {
																				v469 = splat64(2611923443488327891u64 as u64);
																				break 'b82;
																			}
																		}
																		v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																		v471 = (words1(v349)[first(&v457) & 15] as u32);
																		v472 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v470, 0u32, v471, v469);
																		(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																		(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v349)[last(&v457)] as u32));
																		(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v472, (32u64 as u32) % 64))))[last(&v457)] as u32));
																		v479 = (((v57 as u64)) as *const u32).read_unaligned();
																		(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v479 as u32), (lo::<1, 2>(v472))))[last(&v457)] as u32));
																		v483 = orr_r(v455, v457);
																		v446 = v483;
																		break 'b72;
																	} else {
																		v446 = v455;
																		break 'b72;
																	}
																} else {
																	v446 = v353;
																	break 'b72;
																}
															}
															v447 = bic_r(v358, v446);
															v448 = any(&v447);
															if v448 {
																v501 = bsl_r(v447, add_r(v349, splat(1u32 as u32)), v349);
																(v348, v349, v350, v351, v352, v353) = (v447, v501, v387, v399, v400, v446);
																continue 'l47;
															} else {
																(v339, v340, v341, v342, v343, v344) = (v446, v335, v336, v387, v399, v400);
																break 'b48;
															}
														}
													} else {
														(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
														break 'b48;
													}
												} else {
													(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
													break 'b48;
												}
											}
										} else {
											(v339, v340, v341, v342, v343, v344) = (v283, v224, v225, v226, v227, v228);
											break 'b48;
										}
									}
									v345 = bic_r(v242, v339);
									v346 = any(&v345);
									if v346 {
										v505 = bsl_r(v345, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v345, v505, v284, v339, v340, v341, v342, v343, v344);
										continue 'l23;
									} else {
										v231 = v339;
										break 'b31;
									}
								} else {
									v231 = v223;
									break 'b31;
								}
							} else {
								v231 = v223;
								break 'b31;
							}
						}
						v232 = bic_r(v168, v231);
						v233 = any(&v232);
						if v233 {
							v509 = ceq_r(v174, splat(0u32 as u32));
							v510 = and_r(v232, v509);
							v511 = orr_r(v231, v510);
							v512 = bic_r(v232, v511);
							v513 = any(&v512);
							if v513 {
								v516 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
								(v520, v521, v522) = (v512, v516, v517);
								'l45: loop {
									'b57: {
										v523 = any(&v520);
										if v523 {
											v531 = clt_r(v521, v522);
											v532 = and_r(v520, v531);
											v533 = any(&v532);
											if v533 {
												v537 = R(core::array::from_fn(|r| vshlq_u32(add_r(v521, v522).0[r], vdupq_n_s32(-1))));
												v538 = i7f5667ca924bf298(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v532, splat64(a0 as u64), v43, v537, v174);
												v540 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v538.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v541 = and_r(v532, v540);
												v542 = bic_r(v532, v540);
												v544 = bsl_r(v541, add_r(v537, splat(1u32 as u32)), v521);
												v545 = bsl_r(v542, v537, v522);
												v546 = bic_r(v532, v511);
												(v520, v521, v522) = (v546, v544, v545);
												continue 'l45;
											} else {
												break 'b57;
											}
										} else {
											break 'b57;
										}
									}
									(((v65 as u64)) as *mut u32).write_unaligned(0u32);
									(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v174)[last(&v512)] as u32));
									(((v57 as u64)) as *mut u32).write_unaligned((words1(v521)[last(&v512)] as u32));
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4adef5d0b1d6806(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(240u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(300u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14336), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15360), 32);
			v83 = (l64(v21)[first(&v2) & 15] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i9acc581e0e096568(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				ie3e77c476c3ba232(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(15360), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16384), 32);
					v128 = (l64(v21)[first(&v124) & 15] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i239ec118486d7ffc(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						i06d1c4855d57ac1e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(16384), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 1]))), v2);
		v149 = lo::<1, 2>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 1])));
		v155 = i8e6cd1afe3a29265(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `room_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4cf99370e18246e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	v0 = k;
	v12 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (cx.fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (cx.fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = ic4f9ac3af44c27c8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(v35, v31);
				v41 = and_r(v38, clt_r(v35, splat(8u32 as u32)));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a2, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v49 = add_r(v21, splat(32u32 as u32));
					v51 = add_r(v49, mul_r(splat(4u32 as u32), v35));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = lda_u32(v48, v42);
					sta_u32(v48, v42, add_r(v55, v54));
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35) = (v58, v63);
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

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4d5cdf535c2f234(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i47a7e4387b8867c4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = i1fa64e76d1457fbf(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib509146391515c42(cx: Cx) {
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
	i9b660c9f5381342f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib50d47827f9a7c3d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v60: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v100: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v128: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: u32;
	let mut v173: u64;
	let mut v169: bool;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v204: u32;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v230: u32;
	let mut v232: u32;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v257: u32;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v277: u32;
	let mut v279: u32;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v297: u32;
	let mut v300: u64;
	let mut v301: u32;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v318: u32;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v344: u64;
	let mut v345: u32;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v353: u64;
	let mut v354: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v365: u64;
	let mut v363: bool;
	let mut v370: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v390: u32;
	v18 = k;
	v48 = 0u32;
	v60 = false;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (cx.fp as u64).wrapping_add(7936);
	v73 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v75 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, a27);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v100 = add_r(splat(a27.wrapping_sub(v82).wrapping_mul(16u32) as u32), a28);
			v105 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v100, splat(v105 as u32));
			v107 = v106;
			v108 = bic_r(v18, v107);
			v109 = any(&v108);
			if v109 {
				'b8: {
					v112 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v113 = (v112 != 0u32);
					if v113 {
						v128 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v124 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v126 = bsl_r(v108, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
						v128 = v126;
						break 'b8;
					}
				}
				v129 = bsl_r(v108, v128, v106);
				v116 = v129;
				break 'b7;
			} else {
				v116 = v106;
				break 'b7;
			}
		}
		v117 = v116;
		v118 = and_r(v18, v117);
		v119 = bic_r(v18, v118);
		v120 = any(&v119);
		if v120 {
			v132 = cne_r(v100, splat(0u32 as u32));
			v133 = and_r(v119, v132);
			v134 = orr_r(v118, v133);
			v135 = bic_r(v119, v134);
			v136 = any(&v135);
			if v136 {
				'b20: {
					'b15: {
						v140 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v142 == 4u32)) {
							break 'b15;
						} else {
							if ((v142 == 3u32)) {
								break 'b15;
							} else {
								(v167, v168) = (v135, v134);
								break 'b20;
							}
						}
					}
					v147 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v135, v72, v147);
					v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v154 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v135, v97, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v150)) as u64)));
					v156 = splat(if ((!v154)) { u32::MAX } else { 0 });
					v157 = and_r(v135, v156);
					v158 = orr_r(v134, v157);
					v159 = bic_r(v135, v158);
					v160 = any(&v159);
					if v160 {
						v172 = (((v86.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v159, v72, v172);
						(((v173.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						if ((v142 == 3u32)) {
							return ;
						} else {
							(v167, v168) = (v159, v158);
							break 'b20;
						}
					} else {
						(v167, v168) = (v159, v158);
						break 'b20;
					}
				}
				v169 = any(&v167);
				if v169 {
					v182 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v167, v72, v182);
					v185 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v167, v72, v185);
					v187 = v186.wrapping_add(352u64);
					v188 = (((v187 as u64)) as *const u32).read_unaligned();
					v189 = (v188 == 0u32);
					v190 = splat(if v189 { u32::MAX } else { 0 });
					v191 = bic_r(v167, v190);
					v192 = v186.wrapping_add(356u64);
					v193 = (((base_on(&v191, (v192 as u64)) as u64)) as *const u32).read_unaligned();
					v196 = splat(if ((v189 | ((v193 != 0u32)))) { u32::MAX } else { 0 });
					v197 = and_r(v167, v196);
					v198 = orr_r(v168, v197);
					v199 = bic_r(v167, v198);
					v200 = any(&v199);
					if v200 {
						'b29: {
							v204 = (((v186.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v206 = splat(if ((v204 != 0u32)) { u32::MAX } else { 0 });
							v207 = and_r(v199, v206);
							v208 = any(&v207);
							if v208 {
								(((v192 as u64)) as *mut u32).write_unaligned(1u32);
								v212 = orr_r(v198, v207);
								v215 = v212;
								break 'b29;
							} else {
								v215 = v198;
								break 'b29;
							}
						}
						v216 = bic_r(v199, v215);
						v217 = any(&v216);
						if v217 {
							'b35: {
								if v217 {
									(v221, v222, v223, v224, v225, v226, v227, v228) = (0u32, splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l34: loop {
										'b42: {
											v230 = v140.wrapping_mul(8u32).wrapping_add(v221);
											v232 = (((v183.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v238 = (((v183.wrapping_add(((v232.wrapping_add(128u32.wrapping_mul(v230)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v240 = bsl_r(v216, splat(if ((v238 != 0u32)) { u32::MAX } else { 0 }), v222);
											v242 = ceq_r(v240, R([vdupq_n_u32(0); 1]));
											v243 = and_r(v216, v242);
											v244 = bic_r(v216, v243);
											v245 = bic_r(v244, v215);
											v246 = any(&v245);
											if v246 {
												'b45: {
													v257 = (((v86.wrapping_add((((2u32.wrapping_add(v221) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v245, v72, v257);
													v260 = (((v258.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													v262 = bsl_r(v245, splat(if ((v260 == 810440018u32)) { u32::MAX } else { 0 }), v223);
													v263 = v262;
													v264 = and_r(v245, v263);
													v265 = bic_r(v245, v263);
													v266 = any(&v264);
													if v266 {
														v277 = (((v258.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v279 = (((v258.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v281 = splat(if ((v277 < v279)) { u32::MAX } else { 0 });
														v282 = and_r(v264, v281);
														v283 = bic_r(v264, v281);
														v285 = bsl_r(v283, splat(v279 as u32), bsl_r(v282, splat(v277 as u32), v224));
														v286 = bsl_r(v264, v285, v225);
														(v289, v290) = (v286, v285);
														break 'b45;
													} else {
														(v289, v290) = (v225, v224);
														break 'b45;
													}
												}
												v291 = bsl_r(v265, splat(0u32 as u32), v289);
												v293 = (((base_on(&v264, (v258.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v295 = bsl_r(v265, splat(0u32 as u32), bsl_r(v264, splat(v293 as u32), v226));
												v297 = 384u32.wrapping_add(8u32.wrapping_mul(v221));
												v300 = v186.wrapping_add(((v297.wrapping_add(4u32) as u64)));
												v301 = (((v300 as u64)) as *const u32).read_unaligned();
												v303 = cgt_r(v295, splat(0u32 as u32));
												v304 = and_r(v245, v303);
												v305 = bsl_r(v304, splat(if true { u32::MAX } else { 0 }), v227);
												v307 = cgt_r(v291, splat(v301 as u32));
												v308 = and_r(v245, v307);
												v309 = bsl_r(v308, splat(if true { u32::MAX } else { 0 }), v228);
												if ((v142 == 2u32)) {
													(((v186.wrapping_add(((v297 as u64))) as u64)) as *mut u32).write_unaligned(v301);
													(((v300 as u64)) as *mut u32).write_unaligned((words1(v291)[last(&v245)] as u32));
													(v269, v270, v271, v272, v273, v274) = (v262, v290, v291, v295, v305, v309);
													break 'b42;
												} else {
													(v269, v270, v271, v272, v273, v274) = (v262, v290, v291, v295, v305, v309);
													break 'b42;
												}
											} else {
												(v269, v270, v271, v272, v273, v274) = (v223, v224, v225, v226, v227, v228);
												break 'b42;
											}
										}
										if v217 {
											v318 = v221.wrapping_add(1u32);
											if v217 {
												if ((v318 < 8u32)) {
													(v221, v222, v223, v224, v225, v226, v227, v228) = (v318, v240, v269, v270, v271, v272, v273, v274);
													continue 'l34;
												} else {
													(v248, v249) = (v273, v274);
													break 'b35;
												}
											} else {
												(v248, v249) = (v273, v274);
												break 'b35;
											}
										} else {
											(v248, v249) = (v273, v274);
											break 'b35;
										}
									}
								} else {
									(v248, v249) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									break 'b35;
								}
							}
							if v217 {
								if ((v142 == 2u32)) {
									return ;
								} else {
									if v217 {
										'b58: {
											v331 = v248;
											v332 = and_r(v216, v331);
											v333 = any(&v332);
											if v333 {
												(((v192 as u64)) as *mut u32).write_unaligned(2u32);
												v337 = orr_r(v215, v332);
												v340 = v337;
												break 'b58;
											} else {
												v340 = v215;
												break 'b58;
											}
										}
										v341 = bic_r(v216, v340);
										v342 = any(&v341);
										if v342 {
											'b65: {
												v344 = v186.wrapping_add(364u64);
												v345 = (((v344 as u64)) as *const u32).read_unaligned();
												v347 = splat(if ((v345 == 1u32)) { u32::MAX } else { 0 });
												v348 = and_r(v341, v347);
												v349 = bic_r(v341, v347);
												v350 = any(&v348);
												if v350 {
													'b66: {
														v353 = v186.wrapping_add(372u64);
														v354 = (((v353 as u64)) as *const u32).read_unaligned();
														(((v353 as u64)) as *mut u32).write_unaligned(0u32);
														v357 = splat(if ((v354 != 0u32)) { u32::MAX } else { 0 });
														v358 = and_r(v348, v357);
														v359 = bic_r(v348, v357);
														v360 = any(&v358);
														if v360 {
															v365 = v186.wrapping_add(368u64);
															(((v365 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v354));
															break 'b66;
														} else {
															break 'b66;
														}
													}
													v370 = any(&v359);
													if v370 {
														(((v344 as u64)) as *mut u32).write_unaligned(2u32);
														break 'b65;
													} else {
														break 'b65;
													}
												} else {
													break 'b65;
												}
											}
											'b73: {
												v363 = any(&v349);
												if v363 {
													(((v344 as u64)) as *mut u32).write_unaligned(0u32);
													v377 = ceq_r(v249, R([vdupq_n_u32(0); 1]));
													v378 = and_r(v349, v377);
													v379 = any(&v378);
													if v379 {
														(((v192 as u64)) as *mut u32).write_unaligned(1u32);
														v387 = orr_r(v340, v378);
														v382 = v387;
														break 'b73;
													} else {
														v382 = v340;
														break 'b73;
													}
												} else {
													v382 = v340;
													break 'b73;
												}
											}
											v383 = bic_r(v341, v382);
											v384 = any(&v383);
											if v384 {
												v390 = (((v187 as u64)) as *const u32).read_unaligned();
												(((v187 as u64)) as *mut u32).write_unaligned(v390.wrapping_add(1u32));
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
		} else {
			return ;
		}
	}
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib57da8e75113f5e8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 15] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 15] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v32, a3, 1u32);
			v34 = lo::<1, 2>(v33);
			v39 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v41 = clt_r(v34, v39);
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				v50 = sub_r(v34, v39);
				v55 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v43);
				v57 = add_r(v39, mul_r(v50, v55));
				v58 = i6373cc6fa5c86f8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v43, a0, a1, a2, 0u32, a3);
				v60 = bsl_r(v43, add_r(v57, v58), v34);
				v48 = v60;
				break 'b5;
			} else {
				v48 = v34;
				break 'b5;
			}
		} else {
			v46 = icb17f1b9c2a279ef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib59d33d75e13bd74(cx: Cx) {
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
	ia1417ac6134723cb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5abdbd87f9eaa7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	v3 = k;
	v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
	v13 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v3, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v3, 208);
	v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
	v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
	v24 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v3, 64);
	v27 = (((v17 as u64)) as *const u32).read_unaligned();
	v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
	v29 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
	v33 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v3, 64);
	v35 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
	v38 = fla((cx.fp as u64).wrapping_add(28416), 104);
	idf42c7c789694004(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v32 as u64), v10, v37);
	v40 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v3, 64);
	v44 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
	v48 = cne_r(v46, splat(0u32 as u32));
	v49 = bic_r(v3, v48);
	v50 = fla((cx.fp as u64).wrapping_add(25164), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25164)) as *const u8, iota(0), 104);
	v52 = mul_r(splat(2u32 as u32), v51);
	v53 = fla((cx.fp as u64).wrapping_add(25180), 104);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(25180)) as *const u8, iota(0), 104);
	return bsl_r(v49, mul_r(v52, v54), splat(0u32 as u32));
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5c0ae1a953e5dbc(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i6a146d5ea63a4816(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5f5437f46987cdd(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i19801eb4630a21e4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib60f64bf86bd9493(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v68: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v108: R<1>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v114: bool;
	let mut v97: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v142: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a2 as u64)) as *const u64).read_unaligned();
		v28 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v30 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v33 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = mul_r(splat(8u32 as u32), v30);
			v40 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(0u32 as u32))));
			v43 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v40), 1);
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
			v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v47), 1);
			v53 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(1u32 as u32))));
			v56 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v53), 1);
			(v64, v65, v66, v67) = (v34, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v68 = any(&v64);
					if v68 {
						v77 = clt_r(v65, a6);
						v78 = and_r(v64, v77);
						v79 = any(&v78);
						if v79 {
							v82 = i5556602a8876c188(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v78, splat64(a0 as u64), splat64(a1 as u64), v43, v50, v56, v65);
							v86 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v78, v65), 8);
							v88 = ne64(v82, v86);
							v89 = and_r(v78, v88);
							v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v66);
							v91 = orr_r(v67, v89);
							v92 = bic_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = bsl_r(v92, add_r(v65, splat(1u32 as u32)), v65);
								(v64, v65, v66, v67) = (v92, v97, v90, v91);
								continue 'l3;
							} else {
								(v70, v71) = (v91, v90);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					} else {
						(v70, v71) = (v67, v66);
						break 'b11;
					}
				}
				v72 = bic_r(v34, v70);
				v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v71);
				v74 = orr_r(v70, v72);
				(v59, v60) = (v74, v73);
				break 'b4;
			}
		} else {
			(v59, v60) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v61 = bic_r(v2, v59);
		v62 = any(&v61);
		if v62 {
			v100 = add_r(splat(v28 as u32), a3);
			v104 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v100), 4);
			v105 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v61, a0, v104);
			(v110, v111, v112, v113) = (v61, splat(0u32 as u32), v60, v59);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(v111, a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v123, v105, v30, v111);
							v131 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v123, v111), 8);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v142 = bsl_r(v137, add_r(v111, splat(1u32 as u32)), v111);
								(v110, v111, v112, v113) = (v137, v142, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v61, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v60;
			break 'b13;
		}
	}
	return v108;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6517f9c6a3543c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib66a7f0543fbdb4c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v22 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v36 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v56 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i253c10dbddb747fa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6b7579ffc8d6022(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v139: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v153: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v221: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i0cea48b05781b5c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(a1, and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, a1), 1);
				v84 = i9f20bb6eb9bc9fb3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				v89 = cne_r(and_r(ceq_r(v83, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v90 = and_r(v68, v89);
				v91 = bic_r(v68, v89);
				v92 = any(&v90);
				if v92 {
					'b14: {
						v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v85), 1);
						v100 = bsl_r(v90, v99, splat(0u32 as u32));
						v102 = bsl_w(v90, cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v103 = add_r(a1, splat(4u32 as u32));
						v106 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v103), 1);
						v107 = bsl_r(v90, v106, splat(0u32 as u32));
						v111 = cne_r(and_r(ceq_r(v107, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v112 = and_r(v90, v111);
						v113 = bic_r(v90, v111);
						v114 = bsl_w(v112, v102, splat64(0u64 as u64));
						v115 = any(&v113);
						if v115 {
							'b17: {
								v129 = cne_r(and_r(ceq_r(v107, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v134 = bsl_w(v130, sx64(v100), splat64(0u64 as u64));
								v135 = any(&v131);
								if v135 {
									'b19: {
										v145 = bsl_r(v131, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v148 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v145), 1);
										v149 = bsl_r(v131, v148, splat(0u32 as u32));
										if v135 {
											(v155, v156, v157, v158, v159, v160, v161, v162) = (v131, splat(0u32 as u32), v149, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v166 = cne_r(and_r(clt_r(v156, v157), splat(1)), splat((0i64 as i32) as u32));
													v167 = and_r(v155, v166);
													v168 = bic_r(v155, v166);
													v169 = any(&v167);
													if v169 {
														v177 = add_r(v156, R(core::array::from_fn(|r| vshlq_u32(sub_r(v157, v156).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v179 = bsl_r(v167, R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v158);
														v181 = add_r(add_r(v145, v179), splat(8u32 as u32));
														v184 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v167, v181), 1);
														v186 = and_r(cle_r(v184, a3), splat(1));
														v187 = add_r(v177, splat(1u32 as u32));
														v189 = cne_r(v186, splat((0i64 as i32) as u32));
														v190 = and_r(v167, v189);
														v191 = bic_r(v167, v189);
														v193 = bsl_r(v191, v156, bsl_r(v190, v187, v159));
														v195 = bsl_r(v191, v177, bsl_r(v190, v157, v160));
														v196 = bsl_r(v167, v193, v156);
														v197 = bsl_r(v167, v195, v157);
														(v200, v201, v202, v203, v204) = (v196, v197, v179, v193, v195);
														break 'b24;
													} else {
														(v200, v201, v202, v203, v204) = (v156, v157, v158, v159, v160);
														break 'b24;
													}
												}
												v205 = bsl_r(v168, v200, v161);
												v206 = orr_r(v162, v168);
												v207 = bic_r(v155, v206);
												v208 = any(&v207);
												if v208 {
													(v155, v156, v157, v158, v159, v160, v161, v162) = (v207, v200, v201, v202, v203, v204, v205, v206);
													continue 'l18;
												} else {
													v171 = v205;
													break 'b19;
												}
											}
										} else {
											v171 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v135 {
										v214 = add_r(add_r(v145, R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v217 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v214), 1);
										v221 = bsl_w(v131, orr_r(shl64(cat_w(v217, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v102), v134);
										v152 = v221;
										break 'b17;
									} else {
										v152 = v134;
										break 'b17;
									}
								} else {
									v152 = v134;
									break 'b17;
								}
							}
							v153 = bsl_w(v113, v152, v114);
							v138 = v153;
							break 'b14;
						} else {
							v138 = v114;
							break 'b14;
						}
					}
					v139 = bsl_w(v90, v138, splat64(0u64 as u64));
					v118 = v139;
					break 'b11;
				} else {
					v118 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v121 = ld_u64(base_on(&v91, 0u64.wrapping_add((a0 as u64))), ix_on(v91, v85), 1);
			v123 = bsl_w(v68, bsl_w(v91, v121, v118), v78);
			v95 = v123;
			break 'b8;
		} else {
			v95 = v78;
			break 'b8;
		}
	}
	return v95;
}

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6cd0a9d1121da26(cx: Cx) {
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
	if2680b12b4022af2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

