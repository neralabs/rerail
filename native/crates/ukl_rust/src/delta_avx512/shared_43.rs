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
pub(super) unsafe fn i5b96cd734a7bdb49(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v13: R<1>;
	let mut v31: u32;
	let mut v43: i32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: u64;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v63: u64;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v172: u32;
	let mut v173: bool;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v152: R<2>;
	let mut v153: i64;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v267: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v269: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v307: R<2>;
	let mut v309: u64;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v561: bool;
	let mut v346: u64;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v392: bool;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v543: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v400: u32;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v447: u32;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v455: R<2>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v463: u64;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v484: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v539: R<1>;
	let mut v523: u32;
	let mut v507: R<2>;
	let mut v500: R<2>;
	let mut v501: u32;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v517: u32;
	let mut v521: R<1>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v529: u32;
	let mut v532: u32;
	'b3: {
		v13 = k;
		v31 = 0u32;
		v43 = 0i32;
		v45 = fla(cx.fp as u64 + 512, 80);
		v46 = fla(cx.fp as u64 + 3072, 80);
		i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v48 = fla(cx.fp as u64 + 17408, 80);
		cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		v51 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64 + 512), iota(0), 80); core::ptr::copy(f[first(&v13)] as *const u8, (v51 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
		v55 = a0.wrapping_add(316u64);
		v56 = fla(cx.fp as u64 + 564, 80);
		v57 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		(((v55 as u64)) as *mut u32).write_unaligned((words1(v57)[last(&v13)] as u32));
		v59 = a0.wrapping_add(328u64);
		v60 = fla(cx.fp as u64 + 556, 80);
		v61 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		(((v59 as u64)) as *mut u32).write_unaligned((words1(v61)[last(&v13)] as u32));
		v63 = a0.wrapping_add(332u64);
		v64 = fla(cx.fp as u64 + 560, 80);
		v65 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		(((v63 as u64)) as *mut u32).write_unaligned((words1(v65)[last(&v13)] as u32));
		v67 = a0.wrapping_add(320u64);
		(((v67 as u64)) as *mut u32).write_unaligned(2u32);
		v69 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v71 = ceq_r(v69, v70);
		v72 = v71;
		v73 = bic_r(v13, v72);
		v74 = a0.wrapping_add(304u64);
		v75 = (((base_on(&v73, (v74 as u64)) as u64)) as *const u32).read_unaligned();
		v76 = (v75 == 0u32);
		if v76 {
			v79 = (((base_on(&v73, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v81 = bsl_r(v73, splat(if ((v79 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v76 { u32::MAX } else { 0 }));
			v84 = v81;
			break 'b3;
		} else {
			v84 = splat(if v76 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v86 = orr_r(v71, v84);
	v87 = and_r(v13, v86);
	v88 = bic_r(v13, v87);
	v89 = any(&v88);
	if v89 {
		'b10: {
			v91 = fla(cx.fp as u64 + 576, 80);
			v92 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v93 = v92;
			v94 = and_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((v98 == 0u32)) {
					v106 = orr_r(v87, v94);
					v102 = v106;
					break 'b10;
				} else {
					if v95 {
						'b19: {
							v109 = a0.wrapping_add(280u64);
							v110 = (((v109 as u64)) as *const u64).read_unaligned();
							if ((((((v110.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v117 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v118 = (((v109 as u64)) as *const u64).read_unaligned();
								v126 = lda_u64(add64(v117, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v118.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v94);
								v129 = v126;
								break 'b19;
							} else {
								v129 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v131 = eq64(v129, splat64(0u64 as u64));
						v132 = and_r(v94, v131);
						v133 = orr_r(v87, v132);
						v134 = bic_r(v94, v133);
						v135 = any(&v134);
						if v135 {
							v137 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v139 = lda_u32(add64(v137, splat64(632u64 as u64)), v134);
							(((v67 as u64)) as *mut u32).write_unaligned(3u32);
							v141 = a0.wrapping_add(344u64);
							v143 = v129;
							(((v141 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v143, mul64(splat64(4u64 as u64), add64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v134)] as u64));
							v152 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v153 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v134, a0, 0u32);
							v166 = lda_u32(add64(v152, add64(v129, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v153 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v139)), R([vdupq_n_u32(0); 1])))), v134);
							(((v59 as u64)) as *mut u32).write_unaligned((words1(v166)[last(&v134)] as u32));
							(((v63 as u64)) as *mut u32).write_unaligned(0u32);
							v169 = orr_r(v133, v134);
							v102 = v169;
							break 'b10;
						} else {
							v102 = v133;
							break 'b10;
						}
					} else {
						v102 = v87;
						break 'b10;
					}
				}
			} else {
				v102 = v87;
				break 'b10;
			}
		}
		v103 = bic_r(v88, v102);
		v104 = any(&v103);
		if v104 {
			'b20: {
				v172 = (((v74 as u64)) as *const u32).read_unaligned();
				v173 = (v172 != 0u32);
				if v173 {
					v176 = i33f2bdb609cd97bb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, a1);
					v178 = bsl_r(v103, ceq_r(v176, R([vdupq_n_u32(0); 1])), splat(if v173 { u32::MAX } else { 0 }));
					v181 = v178;
					break 'b20;
				} else {
					v181 = splat(if v173 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v182 = v181;
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v63 as u64)) as *mut u32).write_unaligned(v186);
					v188 = orr_r(v102, v183);
					v191 = v188;
					break 'b25;
				} else {
					v191 = v102;
					break 'b25;
				}
			}
			v192 = bic_r(v103, v191);
			v193 = any(&v192);
			if v193 {
				v195 = i84fc28de2e34f9ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v192, splat64(a0 as u64), v45);
				v196 = v195;
				v197 = and_r(v192, v196);
				v198 = orr_r(v191, v197);
				v199 = bic_r(v192, v198);
				v200 = any(&v199);
				if v200 {
					v203 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((v203 == 0u32)) {
						return ;
					} else {
						if v200 {
							(v211, v212, v213) = (v199, splat(0u32 as u32), splat(v31 as u32));
							'l34: loop {
								'b39: {
									v214 = any(&v211);
									if v214 {
										'b40: {
											v216 = (((v74 as u64)) as *const u32).read_unaligned();
											v217 = clt_r(v212, splat(v216 as u32));
											v218 = v217;
											v219 = and_r(v211, v218);
											v220 = fla(cx.fp as u64 + 568, 80);
											v221 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v223 = and_r(v217, clt_r(v212, v221));
											v224 = v223;
											v225 = and_r(v211, v224);
											v226 = any(&v225);
											if v226 {
												v229 = fla(cx.fp as u64 + 536, 80);
												v230 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v233 = lda_u8(add64(v230, cat_w(v212, R([vdupq_n_u32(0); 1]))), v225);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v242 = bsl_r(v225, and_r((lo::<1, 2>(shrv64(splat64(v236 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v212), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v213);
												v244 = bsl_r(v225, ceq_r(v234, v242), v223);
												(v247, v248) = (v244, v242);
												break 'b40;
											} else {
												(v247, v248) = (v223, v213);
												break 'b40;
											}
										}
										v249 = v247;
										v250 = and_r(v211, v249);
										v251 = any(&v250);
										if v251 {
											v254 = bsl_r(v250, add_r(v212, splat(1u32 as u32)), v212);
											v255 = bic_r(v250, v198);
											(v211, v212, v213) = (v255, v254, v248);
											continue 'l34;
										} else {
											(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v199, splat(0u32 as u32), splat(v31 as u32), v198, splat(v31 as u32), splat(v31 as u32), splat(v43 as u32), splat(v31 as u32), splat(v31 as u32));
											break 'b39;
										}
									} else {
										(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v199, splat(0u32 as u32), splat(v31 as u32), v198, splat(v31 as u32), splat(v31 as u32), splat(v43 as u32), splat(v31 as u32), splat(v31 as u32));
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v267 = any(&v258);
										if v267 {
											v273 = clt_r(v259, splat(2u32 as u32));
											v274 = v273;
											v275 = and_r(v258, v274);
											v276 = (((base_on(&v275, (v74 as u64)) as u64)) as *const u32).read_unaligned();
											v279 = and_r(v273, clt_r(v212, splat(v276 as u32)));
											v280 = and_r(v258, v279);
											v281 = any(&v280);
											if v281 {
												'b54: {
													v284 = ceq_r(v259, splat(1u32 as u32));
													v285 = v284;
													v286 = and_r(v280, v285);
													v287 = (((base_on(&v286, (v74 as u64)) as u64)) as *const u32).read_unaligned();
													v289 = and_r(v284, splat(if ((v287 == 1u32)) { u32::MAX } else { 0 }));
													v290 = v289;
													v291 = and_r(v280, v290);
													v292 = fla(cx.fp as u64 + 544, 80);
													v293 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v295 = and_r(v289, ne64(v293, splat64(0u64 as u64)));
													v296 = v295;
													v297 = and_r(v280, v296);
													v298 = fla(cx.fp as u64 + 552, 80);
													v299 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v302 = and_r(v295, cne_r(v299, splat(2u32 as u32)));
													v303 = and_r(v280, v302);
													v304 = any(&v303);
													if v304 {
														v307 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v309 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v313 = bsl_r(v303, splat(((((v309.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v260);
														v314 = ibf53c59e5948bc5a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v303, v307, v313);
														v316 = ne64(v314, splat64(0u64 as u64));
														v317 = and_r(v303, v316);
														v318 = any(&v317);
														if v318 {
															'b62: {
																v326 = fla(cx.fp as u64 + 6400, 8);
																v327 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, splat64(a0 as u64), 0u32);
																v328 = fla(cx.fp as u64 + 6656, 8);
																v329 = (l64(v314)[first(&v317)] as u64);
																v331 = eq64(v314, splat64(v329 as u64));
																v332 = bic_r(v317, v331);
																v333 = any(&v332);
																if v333 {
																	i8f603172da7af17d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, v314, v327);
																	v337 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v317, 8);
																	break 'b62;
																} else {
																	i4bbe84cec9ce7a4b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, v329, v327);
																	v341 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v317, 8);
																	break 'b62;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v317, 8);
															(((v67 as u64)) as *mut u32).write_unaligned(5u32);
															v346 = a0.wrapping_add(340u64);
															v348 = add64(v314, splat64(136u64 as u64));
															v349 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v351 = sub64(v348, v349);
															(((v346 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v351); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v317)] as u32));
															v355 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															(((v59 as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v317)] as u32));
															v357 = fla(cx.fp as u64 + 6404, 8);
															v358 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															(((v63 as u64)) as *mut u32).write_unaligned((words1(v358)[last(&v317)] as u32));
															v360 = orr_r(v261, v317);
															(v321, v322) = (v360, v313);
															break 'b54;
														} else {
															(v321, v322) = (v261, v313);
															break 'b54;
														}
													} else {
														(v321, v322) = (v261, v260);
														break 'b54;
													}
												}
												'b64: {
													v323 = bic_r(v280, v321);
													v324 = any(&v323);
													if v324 {
														v362 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v323, 80);
														v364 = fla(cx.fp as u64 + 8768, 80);
														v365 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v366 = v365;
														v367 = and_r(v323, v366);
														v368 = bic_r(v323, v366);
														v369 = bsl_r(v367, splat(0u32 as u32), v262);
														v370 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v372 = lda_u32(add64(v370, splat64(36u64 as u64)), v368);
														v373 = bsl_r(v368, v372, v369);
														v374 = bsl_r(v323, v373, v263);
														(v386, v387, v388, v389, v390, v391) = (v323, splat(0u32 as u32), v264, v265, v266, v321);
														'l63: loop {
															v392 = any(&v386);
															if v392 {
																v395 = clt_r(v387, v374);
																v396 = and_r(v386, v395);
																v397 = any(&v396);
																if v397 {
																	v400 = (words1(v387)[first(&v396)] as u32);
																	v401 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v45, v400);
																	v403 = lda_u32(add64(v401, splat64(0u64 as u64)), v396);
																	v405 = lda_u32(add64(v401, splat64(4u64 as u64)), v396);
																	v407 = ceq_r(v259, splat(0u32 as u32));
																	v408 = and_r(v396, v407);
																	v409 = bic_r(v396, v407);
																	v410 = ceq_r(v405, splat(2u32 as u32));
																	v411 = v410;
																	v412 = and_r(v408, v411);
																	v413 = (((base_on(&v412, (v74 as u64)) as u64)) as *const u32).read_unaligned();
																	v417 = bsl_r(v408, and_r(and_r(v410, cge_r(v403, splat(v413 as u32))), splat(1)), v388);
																	v418 = ceq_r(v405, splat(0u32 as u32));
																	v419 = v418;
																	v420 = and_r(v409, v419);
																	v421 = (((base_on(&v420, (v74 as u64)) as u64)) as *const u32).read_unaligned();
																	v425 = bsl_r(v409, and_r(and_r(v418, ceq_r(v403, splat(v421 as u32))), splat(1)), v417);
																	v426 = cne_r(v425, R([vdupq_n_u32(0); 1]));
																	(v429, v430, v431, v432, v433) = (v396, splat(0u32 as u32), v426, v389, v390);
																	'l76: loop {
																		'b81: {
																			v434 = any(&v429);
																			if v434 {
																				v447 = (((v74 as u64)) as *const u32).read_unaligned();
																				v450 = and_r(clt_r(v430, splat(v447 as u32)), v431);
																				v451 = and_r(v429, v450);
																				v452 = any(&v451);
																				if v452 {
																					v455 = add64(v401, splat64(8u64 as u64));
																					v459 = lda_u16(add64(v455, cat_w(mul_r(splat(2u32 as u32), v430), R([vdupq_n_u32(0); 1]))), v451);
																					v461 = bsl_r(v451, v459, v432);
																					v463 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v469 = bsl_r(v451, and_r((lo::<1, 2>(shrv64(splat64(v463 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v430), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v433);
																					v471 = bsl_r(v451, ceq_r(v461, v469), v431);
																					v472 = bic_r(v451, v391);
																					v473 = any(&v472);
																					if v473 {
																						v477 = bsl_r(v472, add_r(v430, splat(1u32 as u32)), v430);
																						(v429, v430, v431, v432, v433) = (v472, v477, v471, v461, v469);
																						continue 'l76;
																					} else {
																						(v436, v437, v438) = (v471, v461, v469);
																						break 'b81;
																					}
																				} else {
																					(v436, v437, v438) = (v431, v432, v433);
																					break 'b81;
																				}
																			} else {
																				(v436, v437, v438) = (v431, v432, v433);
																				break 'b81;
																			}
																		}
																		'b88: {
																			v439 = bic_r(v396, v391);
																			v441 = ceq_r(v436, R([vdupq_n_u32(0); 1]));
																			v442 = and_r(v439, v441);
																			v443 = bic_r(v439, v442);
																			v444 = bic_r(v443, v391);
																			v445 = any(&v444);
																			if v445 {
																				'b89: {
																					v480 = and_r(v444, v407);
																					v481 = any(&v480);
																					if v481 {
																						(((v67 as u64)) as *mut u32).write_unaligned(4u32);
																						i50976ba8df52d266(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v480, splat64(a0 as u64), v401);
																						v490 = orr_r(v391, v480);
																						v493 = v490;
																						break 'b89;
																					} else {
																						v493 = v391;
																						break 'b89;
																					}
																				}
																				v494 = bic_r(v444, v442);
																				v495 = bic_r(v494, v493);
																				v496 = any(&v495);
																				if v496 {
																					'b98: {
																						if v496 {
																							v523 = (((v74 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v523)) {
																								(v500, v501) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v502 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v503 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, splat64(a0 as u64), v501);
																									v505 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, v502, 0u32, v500, v503);
																									if v496 {
																										v529 = v501.wrapping_add(1u32);
																										if v496 {
																											v532 = (((v74 as u64)) as *const u32).read_unaligned();
																											if ((v529 < v532)) {
																												(v500, v501) = (v505, v529);
																												continue 'l99;
																											} else {
																												v507 = v505;
																												break 'b98;
																											}
																										} else {
																											v507 = v505;
																											break 'b98;
																										}
																									} else {
																										v507 = v505;
																										break 'b98;
																									}
																								}
																							} else {
																								v507 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v507 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v508 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																					v509 = (words1(v387)[first(&v495)] as u32);
																					v510 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, v508, 0u32, v509, v507);
																					(((v67 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v495)] as u32));
																					(((v59 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v510, (32u64 as u32) % 64))))[last(&v495)] as u32));
																					v517 = (((v59 as u64)) as *const u32).read_unaligned();
																					(((v63 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v517 as u32), (lo::<1, 2>(v510))))[last(&v495)] as u32));
																					v521 = orr_r(v493, v495);
																					v484 = v521;
																					break 'b88;
																				} else {
																					v484 = v493;
																					break 'b88;
																				}
																			} else {
																				v484 = v391;
																				break 'b88;
																			}
																		}
																		v485 = bic_r(v396, v484);
																		v486 = any(&v485);
																		if v486 {
																			v539 = bsl_r(v485, add_r(v387, splat(1u32 as u32)), v387);
																			(v386, v387, v388, v389, v390, v391) = (v485, v539, v425, v437, v438, v484);
																			continue 'l63;
																		} else {
																			(v377, v378, v379, v380, v381, v382) = (v484, v373, v374, v425, v437, v438);
																			break 'b64;
																		}
																	}
																} else {
																	(v377, v378, v379, v380, v381, v382) = (v391, v373, v374, v388, v389, v390);
																	break 'b64;
																}
															} else {
																(v377, v378, v379, v380, v381, v382) = (v391, v373, v374, v388, v389, v390);
																break 'b64;
															}
														}
													} else {
														(v377, v378, v379, v380, v381, v382) = (v321, v262, v263, v264, v265, v266);
														break 'b64;
													}
												}
												v383 = bic_r(v280, v377);
												v384 = any(&v383);
												if v384 {
													v543 = bsl_r(v383, add_r(v259, splat(1u32 as u32)), v259);
													(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v383, v543, v322, v377, v378, v379, v380, v381, v382);
													continue 'l39;
												} else {
													v269 = v377;
													break 'b47;
												}
											} else {
												v269 = v261;
												break 'b47;
											}
										} else {
											v269 = v261;
											break 'b47;
										}
									}
									v270 = bic_r(v199, v269);
									v271 = any(&v270);
									if v271 {
										v547 = ceq_r(v212, splat(0u32 as u32));
										v548 = and_r(v270, v547);
										v549 = orr_r(v269, v548);
										v550 = bic_r(v270, v549);
										v551 = any(&v550);
										if v551 {
											v554 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v555 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v558, v559, v560) = (v550, v554, v555);
											'l61: loop {
												'b73: {
													v561 = any(&v558);
													if v561 {
														v569 = clt_r(v559, v560);
														v570 = and_r(v558, v569);
														v571 = any(&v570);
														if v571 {
															v575 = R(core::array::from_fn(|r| vshlq_u32(add_r(v559, v560).0[r], vdupq_n_s32(-1))));
															v576 = i39d403de1c2e2313(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v570, splat64(a0 as u64), v45, v575, v212);
															v578 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v576.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v579 = and_r(v570, v578);
															v580 = bic_r(v570, v578);
															v582 = bsl_r(v579, add_r(v575, splat(1u32 as u32)), v559);
															v583 = bsl_r(v580, v575, v560);
															v584 = bic_r(v570, v549);
															(v558, v559, v560) = (v584, v582, v583);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v67 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v212)[last(&v550)] as u32));
												(((v59 as u64)) as *mut u32).write_unaligned((words1(v559)[last(&v550)] as u32));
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

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb0f9bc07158cc2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v200: u32;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v196: R<1>;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u32;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v365: u64;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v320: R<1>;
	let mut v322: R<2>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v333: bool;
	let mut v352: R<1>;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v348: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 41984);
	{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v127);
			v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v133 = 4u32.wrapping_add(v132);
			v134 = (((v81 as u64)) as *const u32).read_unaligned();
			(v137, v138, v139, v140, v141, v142, v143) = (v111, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v144 = any(&v137);
					if v144 {
						v151 = clt_r(v138, splat(v130 as u32));
						v152 = and_r(v137, v151);
						v153 = any(&v152);
						if v153 {
							'b21: {
								v157 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v152, splat(v157 as u32), v139);
								v163 = bsl_r(v152, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v138), splat(3u32 as u32)))), v140);
								v166 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v152, v163), 1);
								v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
								v170 = and_r(v152, v169);
								v171 = bic_r(v152, v170);
								v172 = bic_r(v171, v110);
								v173 = any(&v172);
								if v173 {
									v176 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, splat64(v125 as u64), splat64(v128 as u64), v138, v134);
									v177 = v176;
									v178 = and_r(v172, v177);
									v179 = bic_r(v172, v177);
									v180 = and_r(v166, splat(268435455u32 as u32));
									v182 = bsl_r(v178, add_r(v141, v180), v141);
									v184 = bsl_r(v179, add_r(v142, v180), v142);
									v186 = bsl_r(v179, add_r(v143, splat(1u32 as u32)), v143);
									(v189, v190, v191) = (v182, v184, v186);
									break 'b21;
								} else {
									(v189, v190, v191) = (v141, v142, v143);
									break 'b21;
								}
							}
							v192 = bic_r(v152, v110);
							v193 = any(&v192);
							if v193 {
								v196 = bsl_r(v192, add_r(v138, splat(1u32 as u32)), v138);
								(v137, v138, v139, v140, v141, v142, v143) = (v192, v196, v158, v163, v189, v190, v191);
								continue 'l11;
							} else {
								(v146, v147, v148) = (v190, v189, v191);
								break 'b16;
							}
						} else {
							(v146, v147, v148) = (v142, v141, v143);
							break 'b16;
						}
					} else {
						(v146, v147, v148) = (v142, v141, v143);
						break 'b16;
					}
				}
				if v112 {
					'b26: {
						v200 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v200 != 0u32)) {
							v211 = 0u32;
							break 'b26;
						} else {
							v206 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v206);
							v209 = (((v207.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = v209;
							break 'b26;
						}
					}
					v212 = v78.wrapping_add(28u64);
					v213 = (((v212 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v213);
					v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v217 = 4u32.wrapping_mul(v133);
					v222 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v89, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v211 as u32), v146))), R([vdupq_n_u32(0); 1])));
					v224 = ceq_r(v222, R([vdupq_n_u32(0); 1]));
					v225 = and_r(v111, v224);
					v226 = orr_r(v110, v225);
					v227 = bic_r(v111, v226);
					v228 = any(&v227);
					if v228 {
						v234 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v227, v89, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v216 as u32), v147))), R([vdupq_n_u32(0); 1])));
						v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
						v237 = and_r(v227, v236);
						v238 = orr_r(v226, v237);
						v239 = bic_r(v227, v238);
						v240 = any(&v239);
						if v240 {
							v244 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v244);
							i7fbfc811e7c848d5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v125, v128, v245, v130, v134, 2u32);
							v248 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v248);
							v250 = (((v212 as u64)) as *const u32).read_unaligned();
							v251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v250);
							v253 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v253);
							(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v239, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v216 as u32), splat(v43 as u32), splat(v43 as u32), splat(v211 as u32));
							'l31: loop {
								'b36: {
									v267 = any(&v257);
									if v267 {
										v273 = clt_r(v258, splat(v130 as u32));
										v274 = and_r(v257, v273);
										v275 = any(&v274);
										if v275 {
											'b43: {
												v278 = v128.wrapping_add(324u64);
												v279 = (((v278 as u64)) as *const u32).read_unaligned();
												v280 = bsl_r(v274, splat(v279 as u32), v259);
												v285 = bsl_r(v274, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v280, v258), splat(3u32 as u32)))), v260);
												v288 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v274, v285), 1);
												v291 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v288.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
												v292 = and_r(v274, v291);
												v293 = bic_r(v274, v292);
												v294 = bic_r(v293, v238);
												v295 = any(&v294);
												if v295 {
													'b44: {
														v298 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v294, splat64(v125 as u64), splat64(v128 as u64), v258, v134);
														v299 = v298;
														v300 = and_r(v294, v299);
														v301 = bic_r(v294, v299);
														v302 = any(&v300);
														if v302 {
															v314 = (((v278 as u64)) as *const u32).read_unaligned();
															v315 = bsl_r(v300, splat(v314 as u32), v261);
															v320 = bsl_r(v300, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v315, v258), splat(3u32 as u32)))), v262);
															v322 = add64(splat64(v128 as u64), cat_w(v320, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v320); stj_u32(v300, orr_r(splat(536870912u32 as u32), v263), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v327 = bsl_r(v300, add_r(v263, and_r(v288, splat(268435455u32 as u32))), v263);
															(v330, v331, v332) = (v315, v320, v327);
															break 'b44;
														} else {
															(v330, v331, v332) = (v261, v262, v263);
															break 'b44;
														}
													}
													v333 = any(&v301);
													if v333 {
														v335 = (((v278 as u64)) as *const u32).read_unaligned();
														v336 = bsl_r(v301, splat(v335 as u32), v264);
														v341 = bsl_r(v301, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v336, v258), splat(3u32 as u32)))), v265);
														v343 = add64(splat64(v128 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v341); stj_u32(v301, orr_r(splat(536870912u32 as u32), v266), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v348 = bsl_r(v301, add_r(v266, and_r(v288, splat(268435455u32 as u32))), v266);
														(v305, v306, v307, v308, v309, v310) = (v330, v331, v332, v336, v341, v348);
														break 'b43;
													} else {
														(v305, v306, v307, v308, v309, v310) = (v330, v331, v332, v264, v265, v266);
														break 'b43;
													}
												} else {
													(v305, v306, v307, v308, v309, v310) = (v261, v262, v263, v264, v265, v266);
													break 'b43;
												}
											}
											v311 = bic_r(v274, v238);
											v312 = any(&v311);
											if v312 {
												v352 = bsl_r(v311, add_r(v258, splat(1u32 as u32)), v258);
												(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v311, v352, v280, v285, v305, v306, v307, v308, v309, v310);
												continue 'l31;
											} else {
												(v269, v270) = (v310, v307);
												break 'b36;
											}
										} else {
											(v269, v270) = (v266, v263);
											break 'b36;
										}
									} else {
										(v269, v270) = (v266, v263);
										break 'b36;
									}
								}
								if v240 {
									(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v269)[last(&v239)] as u32));
									(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
									(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v270)[last(&v239)] as u32));
									(((v251.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
									v363 = v254.wrapping_add(336u64);
									v364 = cat_w(v148, R([vdupq_n_u32(0); 1]));
									v365 = (((v363 as u64)) as *const u64).read_unaligned();
									(((v363 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v365 as u64), v364))[last(&v239)] as u64));
									return ;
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
		} else {
			return ;
		}
	}
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bceb8a8fa071697(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v9: R<1>;
	let mut v21: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v99: R<2>;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v209: u64;
	let mut v210: bool;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	v9 = k;
	v21 = 0u64;
	v26 = fla(cx.fp as u64 + 3072, 248);
	cpy(at((cx.fp as u64 + 3072), iota(0), 248), l64(a0), &v9, 88);
	v28 = fla(cx.fp as u64 + 3160, 248);
	v29 = add64(a0, splat64(84u64 as u64));
	v30 = lda_u32(v29, v9);
	v31 = ceq_r(v30, splat(0u32 as u32));
	v32 = v31;
	v33 = bic_r(v9, v32);
	v34 = lda_u64(a0, v33);
	v35 = add64(a0, splat64(8u64 as u64));
	v36 = lda_u64(v35, v33);
	{ let i = words1(iota(0)); stj_u8(v9, and_r(orr_r(v31, eq64(v34, v36)), splat(1)), |j| (((cx.fp as u64 + 3160)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
	v40 = add64(v26, splat64(96u64 as u64));
	v41 = lda_u32(v29, v9);
	v42 = lda_u32(v29, v9);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = bic_r(v9, v44);
	v46 = lda_u64(a0, v45);
	v47 = bsl_w(v45, v46, splat64((0i64 as i64) as u64));
	v48 = fla(cx.fp as u64 + 24064, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24064)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 24068, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24068)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 24072, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24072)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v54 = fla(cx.fp as u64 + 24076, 64);
	{ let i = words1(iota(0)); stj_u32(v9, splat(0u32 as u32), |j| (((cx.fp as u64 + 24076)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 24080, 64);
	{ let i = words1(iota(0)); stj_u32(v9, v41, |j| (((cx.fp as u64 + 24080)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 24088, 64);
	{ let i = words1(iota(0)); stj_u64(v9, v47, |j| (((cx.fp as u64 + 24088)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v60 = fla(cx.fp as u64 + 24096, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24096)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = fla(cx.fp as u64 + 24104, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 24104)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 24112, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(1u64 as u64), |j| (((cx.fp as u64 + 24112)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 24120, 64);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(0u64 as u64), |j| (((cx.fp as u64 + 24120)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v68 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 24064), iota(0), 64), &v9, 64);
	v70 = fla(cx.fp as u64 + 11008, 64);
	cpy(at((cx.fp as u64 + 11008), iota(0), 64), at((cx.fp as u64 + 26112), iota(0), 64), &v9, 64);
	cpy(at((cx.fp as u64 + 3072).wrapping_add(96u64), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 64), &v9, 64);
	v73 = cne_r(ld_u8(((cx.fp as u64 + 3160)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v74 = v73;
	v75 = and_r(v9, v74);
	v76 = fla(cx.fp as u64 + 15360, 248);
	cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v75, 248);
	v78 = bic_r(v9, v75);
	v79 = any(&v78);
	if v79 {
		'b5: {
			v81 = lda_u32(v29, v78);
			v82 = fla(cx.fp as u64 + 13312, 16);
			v83 = add64(a0, splat64(56u64 as u64));
			v84 = add64(a0, splat64(40u64 as u64));
			v85 = fla(cx.fp as u64 + 13824, 16);
			v86 = (l64(v83)[first(&v78)] as u64);
			v88 = eq64(v83, splat64(v86 as u64));
			v89 = bic_r(v78, v88);
			v90 = (l64(v84)[first(&v78)] as u64);
			v92 = eq64(v84, splat64(v90 as u64));
			v93 = bic_r(v78, v92);
			v94 = orr_r(v89, v93);
			v95 = any(&v94);
			if v95 {
				i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v83, v84);
				v99 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v78, 16);
				break 'b5;
			} else {
				if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v86, v90);
				v103 = (cx.fp as u64 + 25088);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v103 as u64); 16], &v78, 16);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 13312), iota(0), 16), at((cx.fp as u64 + 13824), iota(0), 16), &v78, 16);
			v107 = lda_u64(v84, v78);
			v109 = sar64(v107, ((63i64 as i64) as u32) % 64);
			v111 = lda_u64(add64(a0, splat64(48u64 as u64)), v78);
			v112 = eq64(v109, v111);
			v113 = fla(cx.fp as u64 + 3304, 248);
			v114 = (!0u64);
			{ let i = words1(iota(0)); stj_u64(v78, splat64(v114 as u64), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v116 = fla(cx.fp as u64 + 3248, 248);
			{ let i = words1(iota(0)); stj_u32(v78, splat(64u32 as u32), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v118 = fla(cx.fp as u64 + 3256, 248);
			{ let i = words1(iota(0)); stj_u64(v78, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v120 = fla(cx.fp as u64 + 13320, 16);
			v121 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 16);
			v124 = and_r(eq64(v121, splat64((0i64 as i64) as u64)), v112);
			v125 = and_r(v78, v124);
			v126 = any(&v125);
			if v126 {
				v128 = ld_u64(((cx.fp as u64 + 13312)) as *const u8, iota(0), 16);
				v129 = { let w0 = l64(v128); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				{ let i = words1(iota(0)); stj_u32(v125, sub_r(splat(64u32 as u32), (lo::<1, 2>(v129))), |j| (((cx.fp as u64 + 3248)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v133 = cat_w(v81, R([vdupq_n_u32(0); 1]));
				v134 = ld_u32(((cx.fp as u64 + 3248)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v125, add64(shr64(add64(mul64(v133, cat_w(v134, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3304)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				v141 = lda_u64(v84, v125);
				{ let i = words1(iota(0)); stj_u64(v125, v141, |j| (((cx.fp as u64 + 3256)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v146 = fla(cx.fp as u64 + 3232, 248);
			v147 = lda_u64(v35, v78);
			v148 = v147;
			v149 = lda_u64(a0, v78);
			v151 = sub64(v148, v149);
			v152 = { let w0 = l64(v151); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v152))), |j| (((cx.fp as u64 + 3232)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v156 = fla(cx.fp as u64 + 3264, 248);
			v157 = cat_w(v81, R([vdupq_n_u32(0); 1]));
			v158 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
			{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(add64(mul64(v157, cat_w(v158, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), |j| (((cx.fp as u64 + 3264)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v165 = fla(cx.fp as u64 + 3236, 248);
			v166 = { let w0 = l64(v157); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v166))), |j| (((cx.fp as u64 + 3236)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v170 = fla(cx.fp as u64 + 3272, 248);
			v171 = add64(a0, splat64(80u64 as u64));
			v172 = lda_u32(v171, v78);
			v174 = cgt_r(v172, splat(a1 as u32));
			v175 = and_r(v78, v174);
			v176 = bic_r(v78, v174);
			v177 = any(&v175);
			if v177 {
				v179 = v114.checked_div(4u64).unwrap_or(0);
				v182 = v179;
				break 'b11;
			} else {
				v182 = v21;
				break 'b11;
			}
		}
		'b14: {
			v183 = any(&v176);
			if v183 {
				v185 = lda_u32(v171, v176);
				v186 = cat_w(v185, R([vdupq_n_u32(0); 1]));
				v187 = ld_u32(((cx.fp as u64 + 3232)) as *const u8, iota(0), 248);
				v193 = bsl_w(v176, add64(shr64(add64(mul64(v186, cat_w(v187, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v182 as u64));
				v196 = v193;
				break 'b14;
			} else {
				v196 = splat64(v182 as u64);
				break 'b14;
			}
		}
		'b17: {
			{ let i = words1(iota(0)); stj_u64(v78, v196, |j| (((cx.fp as u64 + 3272)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
			v198 = fla(cx.fp as u64 + 3280, 248);
			v199 = lda_u32(v171, v78);
			v201 = cgt_r(v199, splat(a1 as u32));
			v202 = and_r(v78, v201);
			v203 = bic_r(v78, v201);
			v204 = any(&v202);
			if v204 {
				v206 = v114.checked_div(4u64).unwrap_or(0);
				v209 = v206;
				break 'b17;
			} else {
				v209 = v21;
				break 'b17;
			}
		}
		'b20: {
			v210 = any(&v203);
			if v210 {
				v212 = lda_u32(v171, v203);
				v213 = cat_w(v212, R([vdupq_n_u32(0); 1]));
				v214 = ld_u32(((cx.fp as u64 + 3236)) as *const u8, iota(0), 248);
				v220 = bsl_w(v203, add64(shr64(add64(mul64(v213, cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(v209 as u64));
				v223 = v220;
				break 'b20;
			} else {
				v223 = splat64(v209 as u64);
				break 'b20;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v78, v223, |j| (((cx.fp as u64 + 3280)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v227 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v81, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
		v228 = fla(cx.fp as u64 + 3240, 248);
		v230 = lda_u64(add64(a0, splat64(16u64 as u64)), v78);
		v231 = v230;
		v232 = lda_u64(a0, v78);
		v234 = sub64(v231, v232);
		v235 = { let w0 = l64(v234); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, sub_r(splat(64u32 as u32), (lo::<1, 2>(v235))), |j| (((cx.fp as u64 + 3240)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v239 = fla(cx.fp as u64 + 3244, 248);
		v240 = add64(a0, splat64(72u64 as u64));
		v241 = lda_u64(v240, v78);
		v242 = { let w0 = l64(v241); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		{ let i = words1(iota(0)); stj_u32(v78, add_r(splat(7u32 as u32), sub_r(splat(64u32 as u32), (lo::<1, 2>(v242)))), |j| (((cx.fp as u64 + 3244)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v247 = fla(cx.fp as u64 + 3288, 248);
		v248 = lda_u64(v240, v78);
		{ let i = words1(iota(0)); stj_u64(v78, add64(shr64(v248, 6), splat64(2u64 as u64)), |j| (((cx.fp as u64 + 3288)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v252 = fla(cx.fp as u64 + 3296, 248);
		v253 = cat_w(v227, R([vdupq_n_u32(0); 1]));
		v254 = ld_u32(((cx.fp as u64 + 3240)) as *const u8, iota(0), 248);
		v259 = add64(shr64(add64(mul64(v253, cat_w(v254, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v260 = ld_u32(((cx.fp as u64 + 3244)) as *const u8, iota(0), 248);
		{ let i = words1(iota(0)); stj_u64(v78, add64(v259, add64(shr64(add64(mul64(v253, cat_w(v260, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64))), |j| (((cx.fp as u64 + 3296)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		v268 = ld_u64(((cx.fp as u64 + 3264)) as *const u8, iota(0), 248);
		v269 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v270 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v273 = lt64(add64(v269, v270), v268);
		v274 = and_r(v78, v273);
		v275 = bic_r(v78, v273);
		v276 = ld_u64(((cx.fp as u64 + 3272)) as *const u8, iota(0), 248);
		v277 = ld_u64(((cx.fp as u64 + 3280)) as *const u8, iota(0), 248);
		v279 = bsl_w(v275, v268, add64(v276, v277));
		v280 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v282 = lt64(v280, v279);
		v283 = and_r(v78, v282);
		v284 = bic_r(v78, v282);
		v285 = ld_u64(((cx.fp as u64 + 3304)) as *const u8, iota(0), 248);
		v286 = bsl_w(v284, v279, v285);
		v287 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v288 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v291 = lt64(add64(v287, v288), v286);
		v292 = and_r(v78, v291);
		v293 = bic_r(v78, v291);
		v294 = ld_u64(((cx.fp as u64 + 3288)) as *const u8, iota(0), 248);
		v295 = ld_u64(((cx.fp as u64 + 3296)) as *const u8, iota(0), 248);
		v297 = bsl_w(v293, v286, add64(v294, v295));
		v298 = fla(cx.fp as u64 + 3312, 248);
		{ let i = words1(iota(0)); stj_u64(v78, v297, |j| (((cx.fp as u64 + 3312)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
		cpy(at((cx.fp as u64 + 15360), iota(0), 248), at((cx.fp as u64 + 3072), iota(0), 248), &v78, 248);
		return ;
	} else {
		return ;
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bda829dd532738e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v197: R<1>;
	let mut v202: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v206: R<1>;
	let mut v207: u32;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v256: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v308: bool;
	let mut v271: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v344: R<1>;
	let mut v299: R<1>;
	let mut v303: R<1>;
	v13 = k;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 42496);
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words1(v70)[first(&v74)] as u32);
				v80 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(16u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v87, splat64(44u64 as u64)), v135);
				v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v139);
				v141 = ic955a0334a7bbdb3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, splat64(v64 as u64), v93);
				(v144, v145, v146, v147, v148, v149) = (v135, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v150 = any(&v144);
						if v150 {
							v158 = clt_r(v145, v141);
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								v164 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v145));
								v168 = lda_u32(add64(v140, cat_w(add_r(v164, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v159);
								v172 = lda_u32(add64(v140, cat_w(add_r(v164, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v159);
								v174 = bsl_r(v159, add_r(v146, v168), v146);
								v177 = lda_u32(add64(v140, cat_w(v164, R([vdupq_n_u32(0); 1]))), v159);
								v180 = bsl_r(v159, add_r(v147, mul_r(v168, v177)), v147);
								v181 = cgt_r(v168, splat(0u32 as u32));
								v182 = and_r(v172, splat(65535u32 as u32));
								v185 = and_r(v181, cgt_r(v182, v148));
								v186 = and_r(v159, v185);
								v187 = bsl_r(v186, v182, v148);
								v191 = bsl_r(v159, add_r(v149, mul_r(v168, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v149);
								v192 = bic_r(v159, v134);
								v193 = any(&v192);
								if v193 {
									v197 = bsl_r(v192, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149) = (v192, v197, v174, v180, v187, v191);
									continue 'l10;
								} else {
									(v152, v153, v154, v155) = (v191, v174, v180, v187);
									break 'b15;
								}
							} else {
								(v152, v153, v154, v155) = (v149, v146, v147, v148);
								break 'b15;
							}
						} else {
							(v152, v153, v154, v155) = (v149, v146, v147, v148);
							break 'b15;
						}
					}
					(v200, v201) = (v135, splat(16u32 as u32));
					'l18: loop {
						'b23: {
							v202 = any(&v200);
							if v202 {
								v231 = clt_r(v201, mul_r(splat(2u32 as u32), add_r(v152, v153)));
								v232 = and_r(v200, v231);
								v233 = any(&v232);
								if v233 {
									v237 = bsl_r(v232, mul_r(v201, splat(2u32 as u32)), v201);
									v238 = bic_r(v232, v134);
									(v200, v201) = (v238, v237);
									continue 'l18;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v206 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v141)), splat(7u32 as u32));
						v207 = (!7u32);
						v208 = and_r(v206, splat(v207 as u32));
						v210 = add_r(v208, mul_r(splat(8u32 as u32), v201));
						v211 = mul_r(splat(4u32 as u32), v153);
						v212 = add_r(v210, v211);
						v215 = and_r(add_r(add_r(v212, v211), splat(7u32 as u32)), splat(v207 as u32));
						v217 = add_r(v215, mul_r(splat(4u32 as u32), v154));
						v218 = cat_w(v217, R([vdupq_n_u32(0); 1]));
						v219 = (l64(v103)[first(&v135)] as u64);
						v220 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v219, 11u32, v218);
						v222 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
						v223 = and_r(v135, v222);
						v224 = orr_r(v134, v223);
						v225 = bic_r(v135, v224);
						v226 = any(&v225);
						if v226 {
							(v243, v244, v245, v246) = (v225, splat(0u32 as u32), splat(0u32 as u32), v215);
							'l26: loop {
								'b31: {
									v247 = any(&v243);
									if v247 {
										v250 = clt_r(v244, v141);
										v251 = and_r(v243, v250);
										v252 = any(&v251);
										if v252 {
											v256 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v244));
											v258 = add64(v140, cat_w(v256, R([vdupq_n_u32(0); 1])));
											v259 = lda_u32(v258, v251);
											v263 = lda_u32(add64(v140, cat_w(add_r(v256, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v251);
											sta_u32(v258, v251, v245);
											(v267, v268, v269, v270) = (v251, splat(0u32 as u32), v245, v246);
											'l32: loop {
												'b42: {
													v271 = any(&v267);
													if v271 {
														v279 = clt_r(v268, v263);
														v280 = and_r(v267, v279);
														v281 = any(&v280);
														if v281 {
															sta_u32(add64(v140, cat_w(add_r(v210, mul_r(splat(4u32 as u32), v269)), R([vdupq_n_u32(0); 1]))), v280, v270);
															v290 = bsl_r(v280, add_r(v269, splat(1u32 as u32)), v269);
															v293 = bsl_r(v280, add_r(v270, mul_r(splat(4u32 as u32), v259)), v270);
															v294 = bic_r(v280, v224);
															v295 = any(&v294);
															if v295 {
																v299 = bsl_r(v294, add_r(v268, splat(1u32 as u32)), v268);
																(v267, v268, v269, v270) = (v294, v299, v290, v293);
																continue 'l32;
															} else {
																(v273, v274) = (v290, v293);
																break 'b42;
															}
														} else {
															(v273, v274) = (v269, v270);
															break 'b42;
														}
													} else {
														(v273, v274) = (v269, v270);
														break 'b42;
													}
												}
												v275 = bic_r(v251, v224);
												v276 = any(&v275);
												if v276 {
													v303 = bsl_r(v275, add_r(v244, splat(1u32 as u32)), v244);
													(v243, v244, v245, v246) = (v275, v303, v273, v274);
													continue 'l26;
												} else {
													(v306, v307) = (v225, splat(0u32 as u32));
													break 'b31;
												}
											}
										} else {
											(v306, v307) = (v225, splat(0u32 as u32));
											break 'b31;
										}
									} else {
										(v306, v307) = (v225, splat(0u32 as u32));
										break 'b31;
									}
								}
								'l31: loop {
									'b39: {
										v308 = any(&v306);
										if v308 {
											v329 = clt_r(v307, mul_r(splat(2u32 as u32), v201));
											v330 = and_r(v306, v329);
											v331 = any(&v330);
											if v331 {
												sta_u32(add64(v140, cat_w(add_r(v208, mul_r(splat(4u32 as u32), v307)), R([vdupq_n_u32(0); 1]))), v330, splat(0u32 as u32));
												v339 = bic_r(v330, v224);
												v340 = any(&v339);
												if v340 {
													v344 = bsl_r(v339, add_r(v307, splat(1u32 as u32)), v307);
													(v306, v307) = (v339, v344);
													continue 'l31;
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
									sta_u32(add64(v140, splat64(448u64 as u64)), v225, v141);
									sta_u32(add64(v140, splat64(452u64 as u64)), v225, v153);
									sta_u32(add64(v140, splat64(456u64 as u64)), v225, v155);
									sta_u32(add64(v140, splat64(480u64 as u64)), v225, v201);
									sta_u32(add64(v140, splat64(484u64 as u64)), v225, v208);
									sta_u32(add64(v140, splat64(488u64 as u64)), v225, v210);
									sta_u32(add64(v140, splat64(504u64 as u64)), v225, v212);
									sta_u32(add64(v140, splat64(492u64 as u64)), v225, v217);
									return ;
								}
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
		i8cc7106cce78125d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5be7e5af8121d65f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	v2 = k;
	v21 = (l64(a0)[first(&v2)] as u64);
	v23 = eq64(a0, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = (l64(a1)[first(&v2)] as u64);
	v27 = eq64(a1, splat64(v25 as u64));
	v28 = bic_r(v2, v27);
	v29 = orr_r(v24, v28);
	v30 = any(&v29);
	if v30 {
		v32 = add64(a0, splat64(248u64 as u64));
		v33 = lda_u64(v32, v2);
		v34 = add64(a0, splat64(308u64 as u64));
		v35 = lda_u32(v34, v2);
		v38 = lda_u32(add64(v33, cat_w(v35, R([vdupq_n_u32(0); 1]))), v2);
		(v42, v43, v44) = (v2, v38, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v42);
				if v45 {
					v104 = cgt_r(sub_r(v43, v44), splat(1u32 as u32));
					v105 = and_r(v42, v104);
					v106 = any(&v105);
					if v106 {
						v110 = R(core::array::from_fn(|r| vshlq_u32(add_r(v44, v43).0[r], vdupq_n_s32(-1))));
						v111 = lda_u64(v32, v105);
						v112 = lda_u32(v34, v105);
						v113 = add_r(v112, splat(64u32 as u32));
						v119 = lda_u32(add64(v111, cat_w(add_r(add_r(v113, mul_r(v110, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v105);
						v121 = cle_r(v119, a2);
						v122 = and_r(v105, v121);
						v123 = bic_r(v105, v121);
						v124 = bsl_r(v122, v110, v44);
						v125 = bsl_r(v123, v110, v43);
						(v42, v43, v44) = (v105, v125, v124);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v47 = lda_u32(v34, v2);
				v48 = add_r(v47, splat(64u32 as u32));
				v50 = add_r(v48, mul_r(v44, splat(32u32 as u32)));
				v51 = lda_u64(v32, v2);
				v54 = lda_u32(add64(v51, cat_w(v50, R([vdupq_n_u32(0); 1]))), v2);
				v55 = lda_u64(v32, v2);
				v59 = lda_u32(add64(v55, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v60 = lda_u64(v32, v2);
				v64 = lda_u32(add64(v60, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v65 = lda_u64(v32, v2);
				v69 = lda_u32(add64(v65, cat_w(add_r(v50, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v70 = lda_u64(v32, v2);
				v74 = lda_u32(add64(v70, cat_w(add_r(v50, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v75 = lda_u64(v32, v2);
				v79 = lda_u32(add64(v75, cat_w(add_r(v50, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v80 = lda_u64(v32, v2);
				v84 = lda_u32(add64(v80, cat_w(add_r(v50, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v85 = sub_r(a2, v84);
				v86 = fla(cx.fp as u64 + 14592, 32);
				v88 = ceq_r(v64, splat(1u32 as u32));
				v89 = bic_r(v2, v88);
				v90 = bsl_r(v89, v69, splat(0u32 as u32));
				v92 = ceq_r(v64, splat(2u32 as u32));
				v93 = bic_r(v2, v92);
				v94 = bsl_r(v93, v74, splat(0u32 as u32));
				v95 = fla(cx.fp as u64 + 15616, 32);
				v96 = (l64(v32)[first(&v2)] as u64);
				v98 = eq64(v32, splat64(v96 as u64));
				v99 = bic_r(v2, v98);
				v100 = any(&v99);
				if v100 {
					i980db000d105f057(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v32, v90, v94, v79);
					v129 = fla(cx.fp as u64 + 23552, 32);
					cpy(at((cx.fp as u64 + 15616), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v2, 32);
					break 'b11;
				} else {
					i7ab273c5ff744081(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v96, v90, v94, v79);
					v133 = fla(cx.fp as u64 + 23552, 32);
					cpy(at((cx.fp as u64 + 15616), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v2, 32);
					break 'b11;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 14592), iota(0), 32), at((cx.fp as u64 + 15616), iota(0), 32), &v2, 32);
				v137 = and_r(v2, v88);
				v138 = any(&v137);
				if v138 {
					'b17: {
						v140 = fla(cx.fp as u64 + 16640, 32);
						v141 = (l64(v32)[first(&v137)] as u64);
						v143 = eq64(v32, splat64(v141 as u64));
						v144 = bic_r(v137, v143);
						v145 = any(&v144);
						if v145 {
							i630d5b4cd364b587(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v137, v32, v69, v74);
							v172 = fla(cx.fp as u64 + 23552, 32);
							cpy(at((cx.fp as u64 + 16640), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v137, 32);
							break 'b17;
						} else {
							i07baecfd5bc39d7d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v137, v141, v69, v74);
							v176 = fla(cx.fp as u64 + 23552, 32);
							cpy(at((cx.fp as u64 + 16640), iota(0), 32), at((cx.fp as u64 + 23552), iota(0), 32), &v137, 32);
							break 'b17;
						}
					}
					cpy(at((cx.fp as u64 + 14592), iota(0), 32), at((cx.fp as u64 + 16640), iota(0), 32), &v137, 32);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v149 = ceq_r(v59, splat(0u32 as u32));
			v150 = bic_r(v2, v149);
			v152 = add_r(v54, bsl_r(v150, splat(56u32 as u32), splat(48u32 as u32)));
			v155 = cat_w(and_r(v152, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v158 = lda_u32(add64(a1, cat_w(v152, R([vdupq_n_u32(0); 1]))), v2);
			v162 = lo::<1, 2>(add64(v155, mul64(sx64(v158), splat64((8i64 as i64) as u64))));
			v166 = add64(a1, cat_w(add_r(v162, mul_r(splat(8u32 as u32), v85)), R([vdupq_n_u32(0); 1])));
			v168 = i71fca4e5bacc05c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v54, v86, v59, bsl_r(v93, splat(0u32 as u32), v74), v85);
			sta_u64(v166, v2, v168);
			return ;
		}
	} else {
		i28cc824f39d3ee7a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2);
		return ;
	}
}

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c4d35252203554d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words1(v161)[first(&v99)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i878aa748ed3ffabc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c51590df517f398(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v28: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	'b3: {
		v1 = k;
		v14 = false;
		v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v20 = fla(cx.fp as u64 + 8960, 368);
			v21 = fla(cx.fp as u64 + 20736, 368);
			i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v16, 0u32, a1, 1u32, a2);
			v23 = fla(cx.fp as u64 + 64512, 368);
			cpy(at((cx.fp as u64 + 20736), iota(0), 368), at((cx.fp as u64 + 64512), iota(0), 368), &v1, 368);
			cpy(at((cx.fp as u64 + 8960), iota(0), 368), at((cx.fp as u64 + 20736), iota(0), 368), &v1, 368);
			v26 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v20);
			(v30, v31, v32, v33, v34, v35) = (v1, v26, splat(if v14 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v36 = any(&v30);
				if v36 {
					v39 = cne_r(v31, splat(4294967295u32 as u32));
					v40 = and_r(v30, v39);
					v41 = any(&v40);
					if v41 {
						'b11: {
							v44 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 2u32);
							v45 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, a0, v16, v31, 3u32);
							v46 = (!a3);
							if v46 {
								v49 = lt64s(splat64(a4 as u64), v44);
								v50 = eq64(splat64(a4 as u64), v44);
								v54 = bsl_r(v40, orr_r(v49, and_r(v50, lt64s(splat64(a5 as u64), v45))), v32);
								v56 = bsl_r(v40, ceq_r(v54, R([vdupq_n_u32(0); 1])), splat(if v46 { u32::MAX } else { 0 }));
								(v59, v60) = (v56, v54);
								break 'b11;
							} else {
								(v59, v60) = (splat(if v46 { u32::MAX } else { 0 }), v32);
								break 'b11;
							}
						}
						'b16: {
							v61 = v59;
							v62 = and_r(v40, v61);
							v63 = bic_r(v40, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v33, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v44, v34);
										v77 = eq64(v44, v34);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v45, v35))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v33);
								v88 = bsl_w(v86, v44, v34);
								v89 = bsl_w(v86, v45, v35);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v33, v34, v35);
								break 'b16;
							}
						}
						if v41 {
							v91 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v40, v20);
							v92 = bsl_r(v40, v91, v31);
							(v30, v31, v32, v33, v34, v35) = (v40, v92, v60, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
							break 'b3;
						}
					} else {
						v28 = v33;
						break 'b3;
					}
				} else {
					v28 = v33;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c687eefac105b19(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c6f1bb8c01832e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v136: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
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
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64 + 7936);
	v81 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64 + 37376);
	{ let f = [(v83 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
	{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v80 as u64) as *mut u8, 176); }
	v86 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(16u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c87232b92f70187(cx: Cx) {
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
	ib86497d43b3aa6d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

