//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab3be8763ceac38(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v12: R<1>;
	let mut v24: u64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v166: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v168: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v169: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v263: bool;
	let mut v202: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v307: R<1>;
	let mut v322: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v324: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v387: bool;
	let mut v347: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v389: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v399: u32;
	let mut v400: R<2>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v416: bool;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v418: R<1>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v505: R<1>;
	let mut v433: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v447: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: u64;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v543: bool;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v545: R<1>;
	let mut v464: R<1>;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v578: bool;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v580: R<1>;
	let mut v595: R<2>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v609: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v613: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v618: R<1>;
	let mut v623: bool;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v625: R<2>;
	let mut v652: R<1>;
	let mut v639: R<2>;
	let mut v640: u32;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v626: R<2>;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v630: R<1>;
	let mut v648: R<1>;
	'b4: {
		v12 = k;
		v24 = 0u64;
		v31 = (l64(a0)[first(&v12) & 15] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v12, v33);
		v35 = any(&v34);
		if v35 {
			v38 = lda_u32(add64(a0, splat64(308u64 as u64)), v12);
			(v44, v45, v46) = (v12, v38, splat(0u32 as u32));
			'l3: loop {
				v47 = any(&v44);
				if v47 {
					v50 = cne_r(v45, splat(4294967295u32 as u32));
					v51 = and_r(v44, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = fla((cx.fp as u64).wrapping_add(768), 80);
							v56 = fla((cx.fp as u64).wrapping_add(3328), 80);
							v57 = (l64(a0)[first(&v51) & 15] as u64);
							v59 = eq64(a0, splat64(v57 as u64));
							v60 = bic_r(v51, v59);
							v61 = any(&v60);
							if v61 {
								i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, a0, v45);
								v65 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v51, 80);
								break 'b11;
							} else {
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v51, v57, v45);
								v69 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v51, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v51, 80);
						v73 = fla((cx.fp as u64).wrapping_add(816), 80);
						v74 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
						v75 = fla((cx.fp as u64).wrapping_add(812), 80);
						v76 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
						v77 = sub_r(v74, v76);
						v78 = fla((cx.fp as u64).wrapping_add(820), 80);
						v79 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
						v80 = bsl_r(v51, v79, v45);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(768), iota(0), 80), &v51, 80);
						v84 = ceq_r(v77, splat(0u32 as u32));
						v85 = and_r(v51, v84);
						v86 = bic_r(v51, v85);
						v87 = any(&v86);
						if v87 {
							'b18: {
								v89 = fla((cx.fp as u64).wrapping_add(832), 80);
								v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v91 = v90;
								v92 = and_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									'b19: {
										v96 = add64(a0, splat64(304u64 as u64));
										v97 = lda_u32(v96, v92);
										v99 = cne_r(v97, splat(0u32 as u32));
										v100 = and_r(v92, v99);
										v101 = bic_r(v92, v99);
										v102 = any(&v100);
										if v102 {
											v110 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
											v112 = lda_u64(add64(a0, splat64(280u64 as u64)), v100);
											v120 = lda_u64(add64(v110, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v112, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v100);
											v123 = v120;
											break 'b19;
										} else {
											v123 = splat64(v24 as u64);
											break 'b19;
										}
									}
									v124 = bsl_w(v101, splat64(0u64 as u64), v123);
									v126 = eq64(v124, splat64(0u64 as u64));
									v127 = and_r(v92, v126);
									v129 = bsl_r(v127, add_r(v46, v77), v46);
									v130 = orr_r(v85, v127);
									v131 = bic_r(v92, v130);
									v132 = any(&v131);
									if v132 {
										v134 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
										v136 = lda_u32(add64(v134, splat64(632u64 as u64)), v131);
										v138 = v124;
										v145 = mul64(shr64(add64(add64(v138, mul64(splat64(4u64 as u64), add64(cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v146 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
										v147 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v131, a0, 0u32);
										v160 = lda_u32(add64(v146, add64(v124, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v136)), R([vdupq_n_u32(0); 1])))), v131);
										(v163, v164, v165) = (v131, v160, v129);
										'l26: loop {
											'b34: {
												v166 = any(&v163);
												if v166 {
													v172 = cne_r(v164, splat(0u32 as u32));
													v173 = and_r(v163, v172);
													v174 = any(&v173);
													if v174 {
														'b41: {
															v177 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
															v179 = sub_r(add_r(v177, v164), splat(1u32 as u32));
															v180 = lda_u32(v96, v173);
															v181 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v173, a0, v55, v179, v180);
															v182 = ceq_r(v181, splat((0i64 as i32) as u32));
															v183 = v182;
															v184 = and_r(v173, v183);
															v185 = any(&v184);
															if v185 {
																v188 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
																v191 = i7f554f2625b61238(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, a0, v55, sub_r(add_r(v188, v164), splat(1u32 as u32)));
																v193 = bsl_r(v184, ceq_r(v191, R([vdupq_n_u32(0); 1])), v182);
																v196 = v193;
																break 'b41;
															} else {
																v196 = v182;
																break 'b41;
															}
														}
														v197 = v196;
														v198 = and_r(v173, v197);
														v200 = bsl_r(v198, add_r(v165, splat(1u32 as u32)), v165);
														if v174 {
															v202 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
															v209 = lda_u32(add64(v202, add64(v145, cat_w(mul_r(splat(4u32 as u32), sub_r(v164, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v173);
															v210 = bsl_r(v173, v209, v164);
															(v163, v164, v165) = (v173, v210, v200);
															continue 'l26;
														} else {
															v168 = v200;
															break 'b34;
														}
													} else {
														v168 = v165;
														break 'b34;
													}
												} else {
													v168 = v165;
													break 'b34;
												}
											}
											v169 = orr_r(v130, v131);
											(v105, v106) = (v169, v168);
											break 'b18;
										}
									} else {
										(v105, v106) = (v130, v129);
										break 'b18;
									}
								} else {
									(v105, v106) = (v85, v46);
									break 'b18;
								}
							}
							v107 = bic_r(v86, v105);
							v108 = any(&v107);
							if v108 {
								'b27: {
									v213 = add64(a0, splat64(304u64 as u64));
									v214 = lda_u32(v213, v107);
									v215 = cne_r(v214, splat(0u32 as u32));
									v216 = v215;
									v217 = and_r(v107, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i4364c1daa2a16163(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v217, a0, v45);
										v223 = bsl_r(v217, ceq_r(v221, R([vdupq_n_u32(0); 1])), v215);
										v226 = v223;
										break 'b27;
									} else {
										v226 = v215;
										break 'b27;
									}
								}
								v227 = v226;
								v228 = and_r(v107, v227);
								v229 = orr_r(v105, v228);
								v230 = bic_r(v107, v229);
								v231 = any(&v230);
								if v231 {
									v233 = i636b15ed0b3b9863(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v230, a0, v55);
									v234 = v233;
									v235 = and_r(v230, v234);
									v236 = add64(a0, splat64(332u64 as u64));
									v237 = lda_u32(v236, v235);
									v238 = add64(a0, splat64(328u64 as u64));
									v239 = lda_u32(v238, v235);
									v242 = bsl_r(v235, add_r(v106, sub_r(v237, v239)), v106);
									v243 = orr_r(v229, v235);
									v244 = bic_r(v230, v243);
									v245 = any(&v244);
									if v245 {
										v248 = lda_u32(v213, v244);
										v250 = ceq_r(v248, splat(0u32 as u32));
										v251 = and_r(v244, v250);
										v253 = bsl_r(v251, add_r(v242, v77), v242);
										v254 = orr_r(v243, v251);
										v255 = bic_r(v244, v254);
										v256 = any(&v255);
										if v256 {
											(v261, v262) = (v255, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v263 = any(&v261);
													if v263 {
														'b50: {
															v271 = lda_u32(v213, v261);
															v272 = clt_r(v262, v271);
															v273 = v272;
															v274 = and_r(v261, v273);
															v275 = fla((cx.fp as u64).wrapping_add(824), 80);
															v276 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
															v278 = and_r(v272, clt_r(v262, v276));
															v279 = v278;
															v280 = and_r(v261, v279);
															v281 = any(&v280);
															if v281 {
																v284 = fla((cx.fp as u64).wrapping_add(792), 80);
																v285 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
																v288 = lda_u8(add64(v285, cat_w(v262, R([vdupq_n_u32(0); 1]))), v280);
																v289 = v288;
																v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v280);
																v298 = bsl_r(v280, ceq_r(v289, and_r((lo::<1, 2>(shrv64(v291, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v262), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v278);
																v301 = v298;
																break 'b50;
															} else {
																v301 = v278;
																break 'b50;
															}
														}
														v302 = v301;
														v303 = and_r(v261, v302);
														v304 = any(&v303);
														if v304 {
															v307 = bsl_r(v303, add_r(v262, splat(1u32 as u32)), v262);
															(v261, v262) = (v303, v307);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v265 = lda_u32(v213, v255);
													v267 = ceq_r(v262, v265);
													v268 = and_r(v255, v267);
													v269 = any(&v268);
													if v269 {
														v310 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v311 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v319, v320, v321) = (v268, v310, v311);
														'l55: loop {
															'b63: {
																v322 = any(&v319);
																if v322 {
																	v327 = clt_r(v320, v321);
																	v328 = and_r(v319, v327);
																	v329 = any(&v328);
																	if v329 {
																		v333 = R(core::array::from_fn(|r| vshlq_u32(add_r(v320, v321).0[r], vdupq_n_s32(-1))));
																		v334 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v328, a0, v55, v333, v262);
																		v336 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v334.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v337 = and_r(v328, v336);
																		v338 = bic_r(v328, v336);
																		v340 = bsl_r(v337, add_r(v333, splat(1u32 as u32)), v320);
																		v341 = bsl_r(v338, v333, v321);
																		(v319, v320, v321) = (v328, v340, v341);
																		continue 'l55;
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															v324 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
															(v344, v345, v346) = (v268, v320, v324);
															'l65: loop {
																'b75: {
																	v347 = any(&v344);
																	if v347 {
																		v355 = clt_r(v345, v346);
																		v356 = and_r(v344, v355);
																		v357 = any(&v356);
																		if v357 {
																			v361 = R(core::array::from_fn(|r| vshlq_u32(add_r(v345, v346).0[r], vdupq_n_s32(-1))));
																			v362 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v356, a0, v55, v361, v262);
																			v364 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v362.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v365 = and_r(v356, v364);
																			v366 = bic_r(v356, v364);
																			v368 = bsl_r(v365, add_r(v361, splat(1u32 as u32)), v345);
																			v369 = bsl_r(v366, v361, v346);
																			(v344, v345, v346) = (v356, v368, v369);
																			continue 'l65;
																		} else {
																			break 'b75;
																		}
																	} else {
																		break 'b75;
																	}
																}
																v351 = bsl_r(v268, add_r(v253, sub_r(v345, v320)), v253);
																v352 = orr_r(v254, v268);
																(v314, v315) = (v352, v351);
																break 'b56;
															}
														}
													} else {
														(v314, v315) = (v254, v253);
														break 'b56;
													}
												}
												v316 = bic_r(v255, v314);
												v317 = any(&v316);
												if v317 {
													v372 = fla((cx.fp as u64).wrapping_add(9216), 80);
													cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v316, 80);
													v374 = fla((cx.fp as u64).wrapping_add(9280), 80);
													v375 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v376 = v375;
													v377 = bic_r(v316, v376);
													v378 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v380 = lda_u32(add64(v378, splat64(36u64 as u64)), v377);
													v381 = bsl_r(v377, v380, splat(0u32 as u32));
													(v384, v385, v386) = (v316, splat(0u32 as u32), splat(4294967295u32 as u32));
													'l64: loop {
														'b72: {
															v387 = any(&v384);
															if v387 {
																v391 = clt_r(v385, v381);
																v394 = and_r(v391, ceq_r(v386, splat(4294967295u32 as u32)));
																v395 = and_r(v384, v394);
																v396 = any(&v395);
																if v396 {
																	v399 = (words1(v385)[first(&v395) & 15] as u32);
																	v400 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v395, v55, v399);
																	v402 = lda_u32(add64(v400, splat64(4u64 as u64)), v395);
																	v403 = ceq_r(v402, splat(2u32 as u32));
																	v404 = v403;
																	v405 = and_r(v395, v404);
																	v407 = lda_u32(add64(v400, splat64(0u64 as u64)), v405);
																	v408 = lda_u32(v213, v405);
																	v410 = and_r(v403, cge_r(v407, v408));
																	(v413, v414, v415) = (v395, splat(0u32 as u32), v410);
																	'l76: loop {
																		'b85: {
																			v416 = any(&v413);
																			if v416 {
																				v425 = lda_u32(v213, v413);
																				v428 = and_r(clt_r(v414, v425), v415);
																				v429 = and_r(v413, v428);
																				v430 = any(&v429);
																				if v430 {
																					v433 = add64(v400, splat64(8u64 as u64));
																					v437 = lda_u16(add64(v433, cat_w(mul_r(splat(2u32 as u32), v414), R([vdupq_n_u32(0); 1]))), v429);
																					v438 = v437;
																					v440 = lda_u64(add64(a0, splat64(280u64 as u64)), v429);
																					v447 = bsl_r(v429, ceq_r(v438, and_r((lo::<1, 2>(shrv64(v440, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v414), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v415);
																					if v430 {
																						v451 = bsl_r(v429, add_r(v414, splat(1u32 as u32)), v414);
																						(v413, v414, v415) = (v429, v451, v447);
																						continue 'l76;
																					} else {
																						v418 = v447;
																						break 'b85;
																					}
																				} else {
																					v418 = v415;
																					break 'b85;
																				}
																			} else {
																				v418 = v415;
																				break 'b85;
																			}
																		}
																		'b96: {
																			v420 = ceq_r(v418, R([vdupq_n_u32(0); 1]));
																			v421 = and_r(v395, v420);
																			v422 = bic_r(v395, v421);
																			v423 = any(&v422);
																			if v423 {
																				i523fbc6dd85233b7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v422, a0, v400);
																				v455 = lda_u32(v236, v422);
																				v456 = lda_u32(v238, v422);
																				v458 = bsl_r(v422, sub_r(v455, v456), v386);
																				v461 = v458;
																				break 'b96;
																			} else {
																				v461 = v386;
																				break 'b96;
																			}
																		}
																		if v396 {
																			v464 = bsl_r(v395, add_r(v385, splat(1u32 as u32)), v385);
																			(v384, v385, v386) = (v395, v464, v461);
																			continue 'l64;
																		} else {
																			v389 = v461;
																			break 'b72;
																		}
																	}
																} else {
																	v389 = v386;
																	break 'b72;
																}
															} else {
																v389 = v386;
																break 'b72;
															}
														}
														if v317 {
															'b88: {
																v467 = ceq_r(v389, splat(4294967295u32 as u32));
																v468 = v467;
																v469 = and_r(v316, v468);
																v470 = lda_u32(v213, v469);
																v472 = and_r(v467, ceq_r(v470, splat(1u32 as u32)));
																v473 = v472;
																v474 = and_r(v316, v473);
																v475 = fla((cx.fp as u64).wrapping_add(800), 80);
																v476 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v478 = and_r(v472, ne64(v476, splat64(0u64 as u64)));
																v479 = v478;
																v480 = and_r(v316, v479);
																v481 = fla((cx.fp as u64).wrapping_add(808), 80);
																v482 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
																v485 = and_r(v478, cne_r(v482, splat(2u32 as u32)));
																v486 = and_r(v316, v485);
																v487 = any(&v486);
																if v487 {
																	v490 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																	v492 = lda_u64(add64(a0, splat64(280u64 as u64)), v486);
																	v496 = ie0d73d43b57738e4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v486, v490, and_r((lo::<1, 2>(shr64(v492, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v498 = v496;
																	v500 = ne64(v498, splat64(0u64 as u64));
																	v501 = and_r(v486, v500);
																	v502 = any(&v501);
																	if v502 {
																		'b97: {
																			v515 = fla((cx.fp as u64).wrapping_add(7168), 8);
																			v516 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, a0, 0u32);
																			v517 = fla((cx.fp as u64).wrapping_add(7424), 8);
																			v518 = (l64(v498)[first(&v501) & 15] as u64);
																			v520 = eq64(v498, splat64(v518 as u64));
																			v521 = bic_r(v501, v520);
																			v522 = any(&v521);
																			if v522 {
																				ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v498, v516);
																				v526 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v501, 8);
																				break 'b97;
																			} else {
																				i71d29fda31e20fed(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v501, v518, v516);
																				v530 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v501, 8);
																				break 'b97;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v501, 8);
																		v534 = fla((cx.fp as u64).wrapping_add(7172), 8);
																		v535 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																		v536 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																		v538 = bsl_r(v501, sub_r(v535, v536), v389);
																		v505 = v538;
																		break 'b88;
																	} else {
																		v505 = v389;
																		break 'b88;
																	}
																} else {
																	v505 = v389;
																	break 'b88;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v316, 80);
															v507 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v508 = v507;
															v509 = bic_r(v316, v508);
															v510 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
															v512 = lda_u32(add64(v510, splat64(36u64 as u64)), v509);
															v513 = bsl_r(v509, v512, splat(0u32 as u32));
															(v540, v541, v542) = (v316, splat(0u32 as u32), v505);
															'l95: loop {
																'b104: {
																	v543 = any(&v540);
																	if v543 {
																		v553 = clt_r(v541, v513);
																		v556 = and_r(v553, ceq_r(v542, splat(4294967295u32 as u32)));
																		v557 = and_r(v540, v556);
																		v558 = any(&v557);
																		if v558 {
																			v561 = (words1(v541)[first(&v557) & 15] as u32);
																			v562 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v557, v55, v561);
																			v564 = lda_u32(add64(v562, splat64(4u64 as u64)), v557);
																			v565 = ceq_r(v564, splat(0u32 as u32));
																			v566 = v565;
																			v567 = and_r(v557, v566);
																			v569 = lda_u32(add64(v562, splat64(0u64 as u64)), v567);
																			v570 = lda_u32(v213, v567);
																			v572 = and_r(v565, ceq_r(v569, v570));
																			(v575, v576, v577) = (v557, splat(0u32 as u32), v572);
																			'l105: loop {
																				'b110: {
																					v578 = any(&v575);
																					if v578 {
																						v587 = lda_u32(v213, v575);
																						v590 = and_r(clt_r(v576, v587), v577);
																						v591 = and_r(v575, v590);
																						v592 = any(&v591);
																						if v592 {
																							v595 = add64(v562, splat64(8u64 as u64));
																							v599 = lda_u16(add64(v595, cat_w(mul_r(splat(2u32 as u32), v576), R([vdupq_n_u32(0); 1]))), v591);
																							v600 = v599;
																							v602 = lda_u64(add64(a0, splat64(280u64 as u64)), v591);
																							v609 = bsl_r(v591, ceq_r(v600, and_r((lo::<1, 2>(shrv64(v602, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v576), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v577);
																							if v592 {
																								v613 = bsl_r(v591, add_r(v576, splat(1u32 as u32)), v576);
																								(v575, v576, v577) = (v591, v613, v609);
																								continue 'l105;
																							} else {
																								v580 = v609;
																								break 'b110;
																							}
																						} else {
																							v580 = v577;
																							break 'b110;
																						}
																					} else {
																						v580 = v577;
																						break 'b110;
																					}
																				}
																				'b116: {
																					v582 = ceq_r(v580, R([vdupq_n_u32(0); 1]));
																					v583 = and_r(v557, v582);
																					v584 = bic_r(v557, v583);
																					v585 = any(&v584);
																					if v585 {
																						(v620, v621, v622) = (v584, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v623 = any(&v620);
																								if v623 {
																									v632 = lda_u32(v213, v620);
																									v634 = clt_r(v621, v632);
																									v635 = and_r(v620, v634);
																									v636 = any(&v635);
																									if v636 {
																										v639 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																										v640 = (words1(v621)[first(&v635) & 15] as u32);
																										v641 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, a0, v640);
																										v643 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v635, v639, 0u32, v622, v641);
																										v644 = bsl_w(v635, v643, v622);
																										if v636 {
																											v648 = bsl_r(v635, add_r(v621, splat(1u32 as u32)), v621);
																											(v620, v621, v622) = (v635, v648, v644);
																											continue 'l115;
																										} else {
																											v625 = v644;
																											break 'b123;
																										}
																									} else {
																										v625 = v622;
																										break 'b123;
																									}
																								} else {
																									v625 = v622;
																									break 'b123;
																								}
																							}
																							v626 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																							v627 = (words1(v541)[first(&v584) & 15] as u32);
																							v628 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v584, v626, 0u32, v627, v625);
																							v630 = bsl_r(v584, (lo::<1, 2>(v628)), v542);
																							v618 = v630;
																							break 'b116;
																						}
																					} else {
																						v618 = v542;
																						break 'b116;
																					}
																				}
																				if v558 {
																					v652 = bsl_r(v557, add_r(v541, splat(1u32 as u32)), v541);
																					(v540, v541, v542) = (v557, v652, v618);
																					continue 'l95;
																				} else {
																					v545 = v618;
																					break 'b104;
																				}
																			}
																		} else {
																			v545 = v542;
																			break 'b104;
																		}
																	} else {
																		v545 = v542;
																		break 'b104;
																	}
																}
																v547 = ceq_r(v545, splat(4294967295u32 as u32));
																v548 = bic_r(v316, v547);
																v551 = bsl_r(v316, add_r(v315, bsl_r(v548, v545, v77)), v315);
																(v44, v45, v46) = (v51, v80, v551);
																continue 'l3;
															}
														} else {
															(v44, v45, v46) = (v51, v80, v315);
															continue 'l3;
														}
													}
												} else {
													(v44, v45, v46) = (v51, v80, v315);
													continue 'l3;
												}
											}
										} else {
											(v44, v45, v46) = (v51, v80, v253);
											continue 'l3;
										}
									} else {
										(v44, v45, v46) = (v51, v80, v242);
										continue 'l3;
									}
								} else {
									(v44, v45, v46) = (v51, v80, v106);
									continue 'l3;
								}
							} else {
								(v44, v45, v46) = (v51, v80, v106);
								continue 'l3;
							}
						} else {
							(v44, v45, v46) = (v51, v80, v46);
							continue 'l3;
						}
					} else {
						v42 = v46;
						break 'b4;
					}
				} else {
					v42 = v46;
					break 'b4;
				}
			}
		} else {
			v40 = i5abd9490dc951ef7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, v31);
			v42 = v40;
			break 'b4;
		}
	}
	return v42;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b0665573fda86c7(cx: Cx) {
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
	i5111c763bc3c6c2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b464611894d5f3a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i1371aefaeddb450a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `rr_string`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bbabb8ecdaf8bf9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(768), 24);
		v12 = fla((cx.fp as u64).wrapping_add(1536), 24);
		i92d18bcf79116696(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
		v14 = fla((cx.fp as u64).wrapping_add(5120), 24);
		cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
		cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v2, 24);
		v17 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v19 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(46u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = fla((cx.fp as u64).wrapping_add(780), 24);
		v23 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v24 = fla((cx.fp as u64).wrapping_add(776), 24);
		v25 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v28 = orr_r(v19, clt_r(sub_r(v23, v25), splat(2u32 as u32)));
		v29 = v28;
		v30 = bic_r(v2, v29);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v32 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v35 = lda_u8(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v30);
		v38 = orr_r(v28, cne_r(v35, splat((34i64 as i32) as u32)));
		v39 = v38;
		v40 = bic_r(v2, v39);
		v41 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v41, cat_w(sub_r(v42, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v40);
		v50 = orr_r(v38, cne_r(v46, splat((34i64 as i32) as u32)));
		v51 = and_r(v2, v50);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v52, 24);
			v57 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u64(v52, v57, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla((cx.fp as u64).wrapping_add(2312), 24);
			v60 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, add_r(v60, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v63 = fla((cx.fp as u64).wrapping_add(2316), 24);
			v64 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, sub_r(v64, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v67 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words1(iota(0)); stj_u8(v52, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			{ let f = at((cx.fp as u64).wrapping_add(2304), iota(0), 24); core::ptr::copy(f[first(&v52) & 15] as *const u8, (a2 as u64) as *mut u8, 24); }
			v70 = ia55144837aaa02c3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v52, v55);
			v71 = bsl_r(v52, v70, splat(if false { u32::MAX } else { 0 }));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v74;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd61252e14df8b9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v104: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v362: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v318: bool;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: u64;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = 0i64;
		v31 = (l64(a0)[first(&v5) & 15] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = (l64(a1)[first(&v5) & 15] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v5, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a2)[first(&v5) & 15] as u64);
		v42 = eq64(a2, splat64(v40 as u64));
		v43 = bic_r(v5, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a3)[first(&v5) & 15] as u64);
		v47 = eq64(a3, splat64(v45 as u64));
		v48 = bic_r(v5, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a4)[first(&v5) & 15] as u64);
		v52 = eq64(a4, splat64(v50 as u64));
		v53 = bic_r(v5, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a4, splat64(324u64 as u64));
				v58 = lda_u32(v57, v5);
				v65 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
				v67 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v72 = lda_u32(add64(a1, cat_w(add_r(v67, mul_r(splat(4u32 as u32), v65)), R([vdupq_n_u32(0); 1]))), v5);
				v76 = lda_u32(add64(a1, cat_w(add_r(v72, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
				v77 = fla((cx.fp as u64).wrapping_add(8960), 288);
				v78 = fla((cx.fp as u64).wrapping_add(18176), 288);
				v79 = orr_r(v44, v53);
				v80 = orr_r(v79, v48);
				v81 = any(&v80);
				if v81 {
					idb9556d98cd15a71(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a1, a2, a4, a5, a3);
					v88 = fla((cx.fp as u64).wrapping_add(48128), 288);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
					break 'b6;
				} else {
					i011241ba9cba4933(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, v31, v35, v40, v50, a5, v45);
					v92 = fla((cx.fp as u64).wrapping_add(48128), 288);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(18176), &v5, 288);
			(v97, v98, v99, v100, v101) = (v5, splat(0u32 as u32), v12, splat64(v30 as u64), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v102 = any(&v97);
					if v102 {
						v108 = clt_r(v98, v76);
						v109 = and_r(v97, v108);
						v110 = any(&v109);
						if v110 {
							'b17: {
								v113 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v109, a1, v65, v98);
								v115 = add64(a1, cat_w(v113, R([vdupq_n_u32(0); 1])));
								v116 = lda_u32(v115, v109);
								v117 = ceq_r(v116, splat(6u32 as u32));
								v120 = orr_r(v117, ceq_r(v116, splat(8u32 as u32)));
								v121 = and_r(v109, v120);
								v122 = orr_r(v99, v121);
								v123 = bic_r(v109, v122);
								v124 = any(&v123);
								if v124 {
									'b18: {
										v129 = add64(a1, cat_w(add_r(v113, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v130 = lda_u32(v129, v123);
										v131 = ceq_r(v130, splat(4294967295u32 as u32));
										v132 = v131;
										v133 = bic_r(v123, v132);
										v134 = any(&v133);
										if v134 {
											v143 = lda_u32(add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v133);
											v146 = bsl_r(v133, cne_r(and_r(v143, splat(255u32 as u32)), splat(255u32 as u32)), v131);
											v149 = v146;
											break 'b18;
										} else {
											v149 = v131;
											break 'b18;
										}
									}
									'b23: {
										v150 = v149;
										v151 = bic_r(v123, v150);
										v152 = any(&v151);
										if v152 {
											v154 = lda_u32(v115, v151);
											v156 = bsl_r(v151, ceq_r(v154, splat(7u32 as u32)), v149);
											v159 = v156;
											break 'b23;
										} else {
											v159 = v149;
											break 'b23;
										}
									}
									v160 = v159;
									v161 = and_r(v123, v160);
									v162 = bic_r(v123, v161);
									v163 = any(&v162);
									if v163 {
										'b28: {
											v168 = lda_u32(add64(a1, cat_w(add_r(v113, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
											v169 = i5dbb430acdf71935(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v162, a2, v168);
											v170 = ceq_r(v169, splat(4294967295u32 as u32));
											v171 = v170;
											v172 = bic_r(v162, v171);
											v173 = any(&v172);
											if v173 {
												v182 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v172);
												v184 = bsl_r(v172, ceq_r(v182, splat(4294967295u32 as u32)), v170);
												v187 = v184;
												break 'b28;
											} else {
												v187 = v170;
												break 'b28;
											}
										}
										'b31: {
											v188 = v187;
											v189 = bic_r(v162, v188);
											v190 = any(&v189);
											if v190 {
												v198 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v189);
												v200 = lda_u32(add64(a2, splat64(324u64 as u64)), v189);
												v206 = lda_u32(add64(a2, cat_w(add_r(add_r(v200, mul_r(splat(128u32 as u32), v198)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v189);
												v209 = bsl_r(v189, ceq_r(cne_r(v206, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v187);
												v212 = v209;
												break 'b31;
											} else {
												v212 = v187;
												break 'b31;
											}
										}
										v213 = v212;
										v214 = and_r(v162, v213);
										v215 = orr_r(v161, v214);
										v216 = bic_r(v162, v122);
										v217 = bic_r(v216, v215);
										v218 = any(&v217);
										if v218 {
											'b36: {
												v220 = lda_u32(v129, v217);
												v221 = add_r(splat(4u32 as u32), v220);
												v222 = lda_u32(v57, v217);
												v229 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v222, a5), v221))), R([vdupq_n_u32(0); 1]))), v217);
												v232 = add64(a1, cat_w(add_r(v113, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v233 = lda_u32(v232, v217);
												v237 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
												v238 = and_r(v217, v237);
												v239 = bic_r(v217, v237);
												v240 = any(&v238);
												if v240 {
													v243 = if4976e744c3f9ba0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v238, a2, a3, v169);
													v246 = v243;
													break 'b36;
												} else {
													v246 = splat(v17 as u32);
													break 'b36;
												}
											}
											'b39: {
												v247 = bsl_r(v239, splat(4294967295u32 as u32), v246);
												v248 = ceq_r(v247, splat(4294967295u32 as u32));
												v251 = and_r(v248, cne_r(and_r(v229, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v252 = v251;
												v253 = and_r(v217, v252);
												v254 = any(&v253);
												if v254 {
													v256 = i26f3e75f9c704aff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v253, a2, a3, v169);
													v258 = bsl_r(v253, cne_r(v256, splat(4294967295u32 as u32)), v251);
													v261 = v258;
													break 'b39;
												} else {
													v261 = v251;
													break 'b39;
												}
											}
											'b42: {
												v262 = v261;
												v263 = and_r(v217, v262);
												v264 = bic_r(v217, v262);
												v265 = any(&v263);
												if v265 {
													v267 = i26f3e75f9c704aff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a2, a3, v169);
													v268 = i26f3e75f9c704aff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a2, a3, v169);
													v269 = lda_u64(a3, v263);
													v271 = lda_u32(add64(a3, splat64(32u64 as u64)), v263);
													v276 = lda_u32(add64(v269, mul64(cat_w(add_r(v271, v268), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v263);
													v277 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v263, a0, v276);
													v279 = lda_u32(add64(v277, splat64(344u64 as u64)), v263);
													v281 = i4387e759169fe8bf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v263, a0, a3, v267, v229, sub_r(v279, splat(1u32 as u32)));
													v282 = bsl_w(v263, v281, v100);
													v285 = v282;
													break 'b42;
												} else {
													v285 = v100;
													break 'b42;
												}
											}
											'b47: {
												v286 = any(&v264);
												if v286 {
													'b48: {
														v289 = cne_r(v247, splat(4294967295u32 as u32));
														v290 = and_r(v264, v289);
														v291 = bic_r(v264, v289);
														v292 = any(&v290);
														if v292 {
															v301 = lda_u64(a3, v290);
															v303 = lda_u32(add64(a3, splat64(32u64 as u64)), v290);
															v308 = lda_u32(add64(v301, mul64(cat_w(add_r(v303, v247), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v290);
															v309 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v290, a0, v308);
															v311 = lda_u32(add64(v309, splat64(344u64 as u64)), v290);
															v313 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v290, v309, v229, sub_r(v311, splat(1u32 as u32)));
															v314 = bsl_w(v290, v313, v285);
															v317 = v314;
															break 'b48;
														} else {
															v317 = v285;
															break 'b48;
														}
													}
													v318 = any(&v291);
													if v318 {
														'b53: {
															v320 = lda_u32(v232, v291);
															v322 = and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
															v323 = lda_u32(v57, v291);
															v330 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v323, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v291);
															v332 = iafe4d9291118365b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v291, v77, v169, v322, v330);
															v339 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v291);
															v340 = sub_r(v339, splat(1u32 as u32));
															v341 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, a0, v332, v229);
															v342 = fla((cx.fp as u64).wrapping_add(36608), 80);
															v343 = (l64(a0)[first(&v291) & 15] as u64);
															v345 = eq64(a0, splat64(v343 as u64));
															v346 = bic_r(v291, v345);
															v347 = any(&v346);
															if v347 {
																i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, a0, v341);
																v351 = fla((cx.fp as u64).wrapping_add(48640), 80);
																cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v291, 80);
																break 'b53;
															} else {
																ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, v343, v341);
																v355 = fla((cx.fp as u64).wrapping_add(48640), 80);
																cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v291, 80);
																break 'b53;
															}
														}
														v358 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v291, v342, v229, v340);
														v359 = bsl_w(v291, v358, v317);
														v295 = v359;
														break 'b47;
													} else {
														v295 = v317;
														break 'b47;
													}
												} else {
													v295 = v285;
													break 'b47;
												}
											}
											v297 = lt64s(v101, v295);
											v298 = and_r(v217, v297);
											v299 = bsl_w(v298, v295, v101);
											(v137, v138) = (v295, v299);
											break 'b17;
										} else {
											(v137, v138) = (v100, v101);
											break 'b17;
										}
									} else {
										(v137, v138) = (v100, v101);
										break 'b17;
									}
								} else {
									(v137, v138) = (v100, v101);
									break 'b17;
								}
							}
							if v124 {
								v362 = bsl_r(v123, add_r(v98, splat(1u32 as u32)), v98);
								(v97, v98, v99, v100, v101) = (v123, v362, v122, v137, v138);
								continue 'l7;
							} else {
								v104 = v138;
								break 'b12;
							}
						} else {
							v104 = v101;
							break 'b12;
						}
					} else {
						v104 = v101;
						break 'b12;
					}
				}
				v105 = add64(v104, splat64((1i64 as i64) as u64));
				v85 = v105;
				break 'b5;
			}
		} else {
			v83 = id797313b72d5f627(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v31, v35, v40, v45, v50, a5);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7beb09495e42abcd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = (cx.fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (cx.fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (cx.fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (cx.fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (cx.fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i20aa398df72222ea(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf9b3c03c2e2e46(cx: Cx) {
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
	i87d69ce36379d94f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2c366430a29231(cx: Cx) {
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
	ifbd24a7f337047a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c92ec3b3189555e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64).wrapping_add(5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64).wrapping_add(5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64).wrapping_add(5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64).wrapping_add(5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64).wrapping_add(5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64).wrapping_add(5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64).wrapping_add(5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64).wrapping_add(5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64).wrapping_add(5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64).wrapping_add(5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64).wrapping_add(5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64).wrapping_add(5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64).wrapping_add(5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64).wrapping_add(5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64).wrapping_add(5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64).wrapping_add(5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64).wrapping_add(5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64).wrapping_add(5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64).wrapping_add(5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64).wrapping_add(5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64).wrapping_add(5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64).wrapping_add(10752);
	core::ptr::copy((v22 as u64) as *const u8, (v64 as u64) as *mut u8, 168);
	return ;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ce3513960295b08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(488u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = i0130cf6b9bd99b69(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d132eff407e66f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 15] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 15] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32(add64(a1, splat64((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v37 = add_r(v35, splat(8u32.wrapping_mul(a3) as u32));
			v38 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(0u32 as u32), 4u32);
			v39 = lo::<1, 2>(v38);
			v40 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(4u32 as u32), 4u32);
			v41 = lo::<1, 2>(v40);
			v43 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
			v44 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, v43, 4u32);
			v45 = lo::<1, 2>(v44);
			v47 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, add_r(v43, splat(4u32 as u32)), 4u32);
			v48 = lo::<1, 2>(v47);
			(v54, v55, v56) = (v1, v45, v48);
			'l3: loop {
				'b9: {
					v57 = any(&v54);
					if v57 {
						v65 = clt_r(v55, v56);
						v66 = and_r(v54, v65);
						v67 = any(&v66);
						if v67 {
							v71 = R(core::array::from_fn(|r| vshlq_u32(add_r(v55, v56).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
							v73 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v66, a0, v41, mul_r(splat(8u32 as u32), v71), 4u32);
							v76 = clt_r((lo::<1, 2>(v73)), a4);
							v77 = and_r(v66, v76);
							v78 = bic_r(v66, v76);
							v80 = bsl_r(v77, add_r(v71, splat(1u32 as u32)), v55);
							v81 = bsl_r(v78, v71, v56);
							(v54, v55, v56) = (v66, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v59 = clt_r(v55, v48);
					v60 = v59;
					v61 = and_r(v1, v60);
					v62 = any(&v61);
					if v62 {
						v85 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a0, v41, mul_r(splat(8u32 as u32), v55), 4u32);
						v88 = bsl_r(v61, ceq_r((lo::<1, 2>(v85)), a4), v59);
						v91 = v88;
						break 'b12;
					} else {
						v91 = v59;
						break 'b12;
					}
				}
				'b15: {
					v92 = v91;
					v93 = and_r(v1, v92);
					v94 = any(&v93);
					if v94 {
						v98 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, a0, v41, add_r(mul_r(splat(8u32 as u32), v55), splat(4u32 as u32)), 4u32);
						v99 = lo::<1, 2>(v98);
						(v102, v103) = (v93, v99);
						break 'b15;
					} else {
						(v102, v103) = (v7, splat(v14 as u32));
						break 'b15;
					}
				}
				v104 = bic_r(v1, v102);
				v105 = bsl_r(v104, splat(0u32 as u32), v103);
				v52 = v105;
				break 'b4;
			}
		} else {
			v50 = i65b6da3150c8ad18(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v52 = v50;
			break 'b4;
		}
	}
	return v52;
}

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d44ac68c857c84a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(107008);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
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
				v113 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v114 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v68, v71, false);
				v116 = fla((cx.fp as u64).wrapping_add(110080), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(110080), &v101, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v101, 216);
				v119 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v120 = v68.wrapping_add(4u64);
				v121 = (((v120 as u64)) as *const u32).read_unaligned();
				v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v121);
				v123 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v122, v124);
				v127 = fla((cx.fp as u64).wrapping_add(93184), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(93184), &v101, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v101, 64);
				v130 = (((v120 as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v130);
				v132 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v134 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v54, v134);
				v136 = fla((cx.fp as u64).wrapping_add(90112), 64);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v138 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v101);
				v141 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, splat64(v135 as u64), v113, v140);
				v143 = fla((cx.fp as u64).wrapping_add(116224), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(116224), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v101, 104);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(0u64 as u64)), v101);
				v151 = clt_r(v82, v149);
				v152 = and_r(v101, v151);
				v153 = any(&v152);
				if v153 {
					ie3d117069d0fb645(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v152, v113, v119, v82);
					i1bb24103d676bb9e(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v152, v113, v119, v82);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v160 = fla((cx.fp as u64).wrapping_add(44800), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
				v162 = fla((cx.fp as u64).wrapping_add(105984), 216);
				cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(105984), &v101, 216);
				v164 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
				v165 = fla((cx.fp as u64).wrapping_add(51712), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v113);
				cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(105984), &v101, 216);
				v169 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v170 = add_r(v164, v169);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v174 = lda_u32(add64(v172, splat64(4u64 as u64)), v101);
				v177 = clt_r(v82, mul_r(v170, v174));
				v178 = and_r(v101, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(58624), 480);
					ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, v113, splat64(v131 as u64));
					v183 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(127488), &v178, 480);
					ib24c268dd0d075e9(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v178, splat64(v131 as u64), v132, v181, v82);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(20152), 216);
			v189 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 216);
			v190 = i9fb1d658080966a8(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v101, v189);
			cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v101, 64);
			v192 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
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
					v219 = fla((cx.fp as u64).wrapping_add(73984), 480);
					ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v206, v113, splat64(v131 as u64));
					v221 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(73984), (cx.fp as u64).wrapping_add(127488), &v206, 480);
					i9bbfa3de7de6073a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v206, v113, splat64(v131 as u64), v219, v82);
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

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d4b297064f2f24b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v21: bool;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v91: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v138: bool;
	let mut v120: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v166: R<1>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v24 = (l64(a0)[first(&v2) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 15] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 15] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a5)[first(&v2) & 15] as u64);
		v40 = eq64(a5, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b7: {
				v46 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
				v49 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v50 = and_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a2, splat64(8u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = mul_r(splat(8u32 as u32), v46);
					v65 = lda_u32(add64(v58, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v72 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v65), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v73 = lda_u64(v57, v50);
					v79 = lda_u32(add64(v73, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					(v87, v88, v89, v90) = (v50, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v10);
					'l6: loop {
						'b14: {
							v91 = any(&v87);
							if v91 {
								v100 = clt_r(v88, a6);
								v101 = and_r(v87, v100);
								v102 = any(&v101);
								if v102 {
									v105 = i9e2726ee64b4bf94(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v101, a0, a1, v65, v72, v79, v88);
									v109 = lda_u64(add64(a5, mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v101);
									v111 = ne64(v105, v109);
									v112 = and_r(v101, v111);
									v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v89);
									v114 = orr_r(v90, v112);
									v115 = bic_r(v101, v114);
									v116 = any(&v115);
									if v116 {
										v120 = bsl_r(v115, add_r(v88, splat(1u32 as u32)), v88);
										(v87, v88, v89, v90) = (v115, v120, v113, v114);
										continue 'l6;
									} else {
										(v93, v94) = (v114, v113);
										break 'b14;
									}
								} else {
									(v93, v94) = (v90, v89);
									break 'b14;
								}
							} else {
								(v93, v94) = (v90, v89);
								break 'b14;
							}
						}
						v95 = bic_r(v50, v93);
						v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v94);
						v97 = orr_r(v93, v95);
						(v82, v83) = (v97, v96);
						break 'b7;
					}
				} else {
					(v82, v83) = (v10, splat(if v21 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v84 = bic_r(v2, v82);
			v85 = any(&v84);
			if v85 {
				v123 = lda_u64(a2, v84);
				v125 = lda_u32(add64(a2, splat64(32u64 as u64)), v84);
				v130 = lda_u32(add64(v123, mul64(cat_w(add_r(v125, a3), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v84);
				v131 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v84, a0, v130);
				(v134, v135, v136, v137) = (v84, splat(0u32 as u32), v83, v82);
				'l15: loop {
					'b22: {
						v138 = any(&v134);
						if v138 {
							v146 = clt_r(v135, a6);
							v147 = and_r(v134, v146);
							v148 = any(&v147);
							if v148 {
								v151 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v147, v131, v46, v135);
								v155 = lda_u64(add64(a5, mul64(cat_w(v135, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v147);
								v157 = ne64(v151, v155);
								v158 = and_r(v147, v157);
								v159 = bsl_r(v158, splat(if false { u32::MAX } else { 0 }), v136);
								v160 = orr_r(v137, v158);
								v161 = bic_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									v166 = bsl_r(v161, add_r(v135, splat(1u32 as u32)), v135);
									(v134, v135, v136, v137) = (v161, v166, v159, v160);
									continue 'l15;
								} else {
									(v140, v141) = (v160, v159);
									break 'b22;
								}
							} else {
								(v140, v141) = (v137, v136);
								break 'b22;
							}
						} else {
							(v140, v141) = (v137, v136);
							break 'b22;
						}
					}
					v142 = bic_r(v84, v140);
					v143 = bsl_r(v142, splat(if true { u32::MAX } else { 0 }), v141);
					v55 = v143;
					break 'b5;
				}
			} else {
				v55 = v83;
				break 'b5;
			}
		} else {
			v53 = ia7c7160ba339c4c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v24, v28, v33, a3, a4, v38, a6);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d51b1de771b419d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d6f31ba3ecb1cd3(cx: Cx) {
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
	ic0206fb476022c19(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d96f2c012fbbf37(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v200: R<1>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<2>;
	let mut v244: R<1>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 15] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 15] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 1])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		ic934d96e4d8e8102(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v49, a1, v53);
		return ;
	}
}

