//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb3339f312c80f4f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v12: R<1>;
	let mut v18: R<1>;
	let mut v23: u8;
	let mut v25: bool;
	let mut v30: i64;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v65: R<1>;
	let mut v66: u8;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v102: R<1>;
	let mut v103: u8;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v125: u64;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v171: u64;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v199: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<1>;
	let mut v161: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v223: bool;
	let mut v230: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v288: u64;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v308: R<1>;
	let mut v304: bool;
	let mut v267: R<1>;
	let mut v316: bool;
	let mut v309: u64;
	let mut v310: u64;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v344: bool;
	let mut v407: R<2>;
	let mut v415: R<1>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v326: u64;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v318: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v420: bool;
	let mut v413: bool;
	let mut v336: R<1>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v373: R<2>;
	let mut v374: u64;
	let mut v377: R<2>;
	let mut v380: u64;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v453: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v391: R<2>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v514: u32;
	let mut v536: bool;
	let mut v475: bool;
	let mut v515: u64;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v523: u32;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: i64;
	let mut v487: u64;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v565: u64;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v494: R<2>;
	let mut v576: R<2>;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v23 = 0u8;
		v25 = false;
		v30 = 0i64;
		v43 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v12, 24);
		{ let i = words1(iota(0)); stj_u64(v12, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v12, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v48 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v12, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v50 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v12, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v52 = add64(v43, splat64(8u64 as u64));
		v53 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v54 = add64(v43, splat64(12u64 as u64));
		v55 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v57 = cge_r(v53, v55);
		v58 = and_r(v12, v57);
		v59 = any(&v58);
		if v59 {
			{ let i = words1(iota(0)); stj_u8(v58, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			(v65, v66) = (v58, 0u8);
			break 'b3;
		} else {
			(v65, v66) = (v18, v23);
			break 'b3;
		}
	}
	'b6: {
		v67 = bic_r(v12, v65);
		v68 = any(&v67);
		if v68 {
			v70 = ld_u64(((cx.fp as u64 + 1280)) as *const u8, iota(0), 24);
			v71 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v67, add_r(v71, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v76 = lda_u8(add64(v70, cat_w(v71, R([vdupq_n_u32(0); 1]))), v67);
			v77 = bsl_r(v67, v76, splat(v66 as u32));
			v80 = v77;
			break 'b6;
		} else {
			v80 = splat(v66 as u32);
			break 'b6;
		}
	}
	'b11: {
		v83 = cne_r(v80, splat(1u32 as u32));
		v84 = and_r(v12, v83);
		v85 = bic_r(v12, v84);
		v86 = any(&v85);
		if v86 {
			'b12: {
				v88 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
				v89 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
				v91 = cge_r(v88, v89);
				v92 = and_r(v85, v91);
				v93 = any(&v92);
				if v93 {
					{ let i = words1(iota(0)); stj_u8(v92, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					(v102, v103) = (v92, 0u8);
					break 'b12;
				} else {
					(v102, v103) = (v18, v23);
					break 'b12;
				}
			}
			'b15: {
				v104 = bic_r(v85, v102);
				v105 = any(&v104);
				if v105 {
					v107 = ld_u64(((cx.fp as u64 + 1280)) as *const u8, iota(0), 24);
					v108 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
					{ let i = words1(iota(0)); stj_u32(v104, add_r(v108, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v113 = lda_u8(add64(v107, cat_w(v108, R([vdupq_n_u32(0); 1]))), v104);
					v114 = bsl_r(v104, v113, splat(v103 as u32));
					v117 = v114;
					break 'b15;
				} else {
					v117 = splat(v103 as u32);
					break 'b15;
				}
			}
			'b19: {
				v118 = v117;
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, a0);
				v120 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v120)[last(&v85)] as u64));
				if v86 {
					(v123, v124) = (0u32, splat(v23 as u32));
					'l18: loop {
						'b24: {
							v125 = a0.wrapping_add(80u64);
							v127 = v125.wrapping_add(((v123 as u64)));
							v128 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
							v129 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
							v131 = cge_r(v128, v129);
							v132 = and_r(v85, v131);
							v133 = any(&v132);
							if v133 {
								{ let i = words1(iota(0)); stj_u8(v132, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
								v140 = bsl_r(v132, splat(0u8 as u32), v124);
								(v143, v144) = (v132, v140);
								break 'b24;
							} else {
								(v143, v144) = (v18, v124);
								break 'b24;
							}
						}
						'b33: {
							v145 = bic_r(v85, v143);
							v146 = any(&v145);
							if v146 {
								v148 = ld_u64(((cx.fp as u64 + 1280)) as *const u8, iota(0), 24);
								v149 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
								{ let i = words1(iota(0)); stj_u32(v145, add_r(v149, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
								v154 = lda_u8(add64(v148, cat_w(v149, R([vdupq_n_u32(0); 1]))), v145);
								v155 = bsl_r(v145, v154, v144);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v144;
								break 'b33;
							}
						}
						(((v127 as u64)) as *mut u8).write_unaligned((words1(v158)[last(&v85)] as u8));
						if v86 {
							v161 = v123.wrapping_add(1u32);
							if v86 {
								if ((v161 < 256u32)) {
									(v123, v124) = (v161, v158);
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b26: {
				if v86 {
					(v169, v170) = (0u32, splat64(v30 as u64));
					'l25: loop {
						v171 = a0.wrapping_add(336u64);
						v174 = v171.wrapping_add((((v169 as u64)).wrapping_mul(4u64)));
						v175 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
						v177 = v175;
						v179 = shr64(v177, (1u64 as u32) % 64);
						v184 = bsl_w(v85, eor_r(v179, sub64(R([vdupq_n_u32(0); 2]), and_r(v177, splat64(1u64 as u64)))), v170);
						(((v174 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(v184)))[last(&v85)] as i32));
						if v86 {
							v199 = v169.wrapping_add(1u32);
							if v86 {
								if ((v199 < 256u32)) {
									(v169, v170) = (v199, v184);
									continue 'l25;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
				} else {
					break 'b26;
				}
			}
			v188 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
			v189 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v191 = ceq_r(v189, R([vdupq_n_u32(0); 1]));
			v192 = and_r(v85, v191);
			v193 = orr_r(v84, v192);
			v194 = bic_r(v85, v193);
			v195 = any(&v194);
			if v195 {
				'b44: {
					v208 = ceq_r(v118, splat(0u32 as u32));
					v209 = and_r(v194, v208);
					v210 = bic_r(v194, v208);
					v211 = any(&v209);
					if v211 {
						v215 = lt64(splat64(64u64 as u64), v188);
						v216 = and_r(v209, v215);
						v217 = orr_r(v193, v216);
						v218 = bic_r(v209, v217);
						v219 = any(&v218);
						if v219 {
							(v227, v228, v229) = (v218, splat(0u32 as u32), splat64(v30 as u64));
							'l47: loop {
								v230 = any(&v227);
								if v230 {
									v234 = lt64(cat_w(v228, R([vdupq_n_u32(0); 1])), v188);
									v235 = and_r(v227, v234);
									v236 = any(&v235);
									if v236 {
										v239 = a0.wrapping_add(1360u64);
										v242 = add64(splat64(v239 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
										v243 = add64(v242, splat64(0u64 as u64));
										v244 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v235, v43);
										v246 = v244;
										v248 = shr64(v246, (1u64 as u32) % 64);
										v253 = bsl_w(v235, eor_r(v248, sub64(R([vdupq_n_u32(0); 2]), and_r(v246, splat64(1u64 as u64)))), v229);
										{ let i = words1(v228); stj_u64(v235, v253, |j| ((0u64.wrapping_add((v239 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v255 = add64(v242, splat64(8u64 as u64));
										v256 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v235, v43);
										{ let i = words1(v228); stj_u64(v235, v256, |j| ((0u64.wrapping_add((v239 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v259 = a0.wrapping_add(16u64);
										v260 = add_r(v228, splat(1u32 as u32));
										(((v259 as u64)) as *mut u64).write_unaligned((l64(cat_w(v260, R([vdupq_n_u32(0); 1])))[last(&v235)] as u64));
										v263 = bic_r(v235, v217);
										v264 = any(&v263);
										if v264 {
											v267 = bsl_r(v263, v260, v228);
											(v227, v228, v229) = (v263, v267, v253);
											continue 'l47;
										} else {
											v222 = v217;
											break 'b44;
										}
									} else {
										v222 = v217;
										break 'b44;
									}
								} else {
									v222 = v217;
									break 'b44;
								}
							}
						} else {
							v222 = v217;
							break 'b44;
						}
					} else {
						v222 = v193;
						break 'b44;
					}
				}
				'b56: {
					v223 = any(&v210);
					if v223 {
						'b61: {
							v271 = ceq_r(v118, splat(1u32 as u32));
							v272 = and_r(v210, v271);
							v273 = bic_r(v210, v271);
							v274 = any(&v272);
							if v274 {
								'b65: {
									v288 = a0.wrapping_add(24u64);
									v289 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v272, v43);
									v291 = v289;
									v293 = shr64(v291, (1u64 as u32) % 64);
									(((v288 as u64)) as *mut i64).write_unaligned((l64(eor_r(v293, sub64(R([vdupq_n_u32(0); 2]), and_r(v291, splat64(1u64 as u64)))))[last(&v272)] as i64));
									if ((!a4)) {
										(v314, v315) = (v272, splat(0u32 as u32));
										'l64: loop {
											'b75: {
												v316 = any(&v314);
												if v316 {
													v321 = clt_r(v315, splat(4096u32 as u32));
													v322 = and_r(v314, v321);
													v323 = any(&v322);
													if v323 {
														v326 = a0.wrapping_add(2384u64);
														{ let i = words1(v315); stj_u32(v322, splat(0u32 as u32), |j| ((0u64.wrapping_add((v326 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v331 = bic_r(v322, v222);
														v332 = any(&v331);
														if v332 {
															v336 = bsl_r(v331, add_r(v315, splat(1u32 as u32)), v315);
															(v314, v315) = (v331, v336);
															continue 'l64;
														} else {
															break 'b75;
														}
													} else {
														break 'b75;
													}
												} else {
													break 'b75;
												}
											}
											v318 = bic_r(v272, v222);
											v308 = v318;
											break 'b65;
										}
									} else {
										v308 = v272;
										break 'b65;
									}
								}
								v309 = a0.wrapping_add(32u64);
								v310 = a0.wrapping_add(40u64);
								if any(&v308) { (((v310 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v308) { (((v309 as u64)) as *mut u64).write_unaligned(0u64); }
								(v339, v340, v341, v342, v343) = (v308, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v222);
								'l70: loop {
									'b84: {
										v344 = any(&v339);
										if v344 {
											v352 = lt64(v340, v188);
											v353 = and_r(v339, v352);
											v354 = any(&v353);
											if v354 {
												'b98: {
													v357 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v353, v43);
													v359 = bsl_w(v353, add64(v341, v357), v341);
													v360 = lt64(splat64(0u64 as u64), v340);
													v362 = and_r(v360, eq64(v357, splat64(0u64 as u64)));
													v365 = orr_r(v362, ge64(v359, splat64(4096u64 as u64)));
													v366 = and_r(v353, v365);
													v367 = bsl_r(v366, splat(if false { u32::MAX } else { 0 }), v342);
													v368 = orr_r(v343, v366);
													v369 = bic_r(v353, v368);
													v370 = any(&v369);
													if v370 {
														v373 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v369, v43);
														v374 = a0.wrapping_add(2384u64);
														v377 = add64(splat64(v374 as u64), mul64(v359, splat64(4u64 as u64)));
														sta_u32(v377, v369, (lo::<1, 2>(v373)));
														v380 = (((v309 as u64)) as *const u64).read_unaligned();
														(((v309 as u64)) as *mut u64).write_unaligned(v380.wrapping_add(1u64));
														v383 = mul64(v373, v373);
														v384 = (((v310 as u64)) as *const u64).read_unaligned();
														(((v310 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v384 as u64), v383))[last(&v369)] as u64));
														break 'b98;
													} else {
														break 'b98;
													}
												}
												if v370 {
													v391 = bsl_w(v369, add64(v340, splat64(1u64 as u64)), v340);
													(v339, v340, v341, v342, v343) = (v369, v391, v359, v367, v368);
													continue 'l70;
												} else {
													(v346, v347) = (v368, v367);
													break 'b84;
												}
											} else {
												(v346, v347) = (v343, v342);
												break 'b84;
											}
										} else {
											(v346, v347) = (v343, v342);
											break 'b84;
										}
									}
									v348 = bic_r(v308, v346);
									v349 = any(&v348);
									if v349 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v302, v303) = (v347, v346);
										break 'b61;
									} else {
										(v302, v303) = (v347, v346);
										break 'b61;
									}
								}
							} else {
								(v302, v303) = (splat(if false { u32::MAX } else { 0 }), v222);
								break 'b61;
							}
						}
						v304 = any(&v273);
						if v304 {
							'b79: {
								v401 = ceq_r(v118, splat(2u32 as u32));
								v402 = and_r(v273, v401);
								v403 = bic_r(v273, v401);
								v404 = any(&v402);
								if v404 {
									v407 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v402, 24);
									(v415, v416, v417, v418, v419) = (v402, splat64(0u64 as u64), splat(if v25 { u32::MAX } else { 0 }), v302, v303);
									'l78: loop {
										'b95: {
											v420 = any(&v415);
											if v420 {
												v428 = lt64(v416, v188);
												v429 = and_r(v415, v428);
												v430 = any(&v429);
												if v430 {
													v433 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v429, v43);
													v434 = v433;
													v435 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v429, v43);
													v437 = v434;
													v438 = ge64s(v437, splat64((0i64 as i64) as u64));
													v442 = bsl_r(v429, and_r(v438, lt64(v437, splat64(4294967296u64 as u64))), v417);
													v444 = ceq_r(v442, R([vdupq_n_u32(0); 1]));
													v445 = and_r(v429, v444);
													v446 = bsl_r(v445, splat(if false { u32::MAX } else { 0 }), v418);
													v447 = orr_r(v419, v445);
													v448 = bic_r(v429, v447);
													v449 = any(&v448);
													if v449 {
														v453 = bsl_w(v448, add64(v416, splat64(1u64 as u64)), v416);
														(v415, v416, v417, v418, v419) = (v448, v453, v442, v446, v447);
														continue 'l78;
													} else {
														(v422, v423) = (v447, v446);
														break 'b95;
													}
												} else {
													(v422, v423) = (v419, v418);
													break 'b95;
												}
											} else {
												(v422, v423) = (v419, v418);
												break 'b95;
											}
										}
										v424 = bic_r(v402, v422);
										v425 = any(&v424);
										if v425 {
											v456 = lt64(splat64(1024u64 as u64), v188);
											v457 = v456;
											v458 = bic_r(v424, v457);
											v459 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v462 = orr_r(v456, ceq_r(v459, R([vdupq_n_u32(0); 1])));
											v463 = and_r(v424, v462);
											v464 = bsl_r(v463, splat(if false { u32::MAX } else { 0 }), v423);
											v465 = orr_r(v422, v463);
											v466 = bic_r(v424, v465);
											v467 = any(&v466);
											if v467 {
												i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v466, a0);
												(v473, v474) = (v466, splat64(0u64 as u64));
												'l113: loop {
													v475 = any(&v473);
													if v475 {
														v478 = lt64(v474, v188);
														v479 = and_r(v473, v478);
														v480 = any(&v479);
														if v480 {
															v483 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, v407);
															v484 = v483;
															v485 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, v407);
															v486 = (l64(v484)[first(&v479)] as i64);
															v487 = (l64(v485)[first(&v479)] as u64);
															ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, a0, v486, v487);
															v489 = bic_r(v479, v465);
															v490 = any(&v489);
															if v490 {
																v494 = bsl_w(v489, add64(v474, splat64(1u64 as u64)), v474);
																(v473, v474) = (v489, v494);
																continue 'l113;
															} else {
																(v411, v412) = (v464, v465);
																break 'b79;
															}
														} else {
															(v411, v412) = (v464, v465);
															break 'b79;
														}
													} else {
														(v411, v412) = (v464, v465);
														break 'b79;
													}
												}
											} else {
												(v411, v412) = (v464, v465);
												break 'b79;
											}
										} else {
											(v411, v412) = (v423, v422);
											break 'b79;
										}
									}
								} else {
									(v411, v412) = (v302, v303);
									break 'b79;
								}
							}
							v413 = any(&v403);
							if v413 {
								'b105: {
									v498 = ceq_r(v118, splat(3u32 as u32));
									v499 = and_r(v403, v498);
									v500 = bic_r(v403, v498);
									v501 = any(&v499);
									if v501 {
										'b112: {
											if ((!a4)) {
												if v501 {
													v514 = 0u32;
													'l114: loop {
														v515 = a0.wrapping_add(51536u64);
														(((v515.wrapping_add((((v514 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v501 {
															v523 = v514.wrapping_add(1u32);
															if v501 {
																if ((v523 < 8192u32)) {
																	v514 = v523;
																	continue 'l114;
																} else {
																	(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
																	break 'b112;
																}
															} else {
																(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
																break 'b112;
															}
														} else {
															(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
															break 'b112;
														}
													}
												} else {
													(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
													break 'b112;
												}
											} else {
												(v531, v532, v533, v534, v535) = (v499, splat64(0u64 as u64), splat64(0u64 as u64), v411, v412);
												break 'b112;
											}
										}
										'l112: loop {
											'b123: {
												v536 = any(&v531);
												if v536 {
													v544 = lt64(v532, v188);
													v545 = and_r(v531, v544);
													v546 = any(&v545);
													if v546 {
														'b136: {
															v549 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v545, v43);
															v551 = bsl_w(v545, add64(v533, v549), v533);
															v552 = lt64(splat64(0u64 as u64), v532);
															v554 = and_r(v552, eq64(v549, splat64(0u64 as u64)));
															v557 = orr_r(v554, ge64(v551, splat64(8192u64 as u64)));
															v558 = and_r(v545, v557);
															v559 = bsl_r(v558, splat(if false { u32::MAX } else { 0 }), v534);
															v560 = orr_r(v535, v558);
															v561 = bic_r(v545, v560);
															v562 = any(&v561);
															if v562 {
																v565 = a0.wrapping_add(51536u64);
																v568 = add64(splat64(v565 as u64), mul64(v551, splat64(4u64 as u64)));
																v569 = i9cf10bdbefc7efb6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v561, v43);
																sta_u32(v568, v561, (lo::<1, 2>(v569)));
																break 'b136;
															} else {
																break 'b136;
															}
														}
														if v562 {
															v576 = bsl_w(v561, add64(v532, splat64(1u64 as u64)), v532);
															(v531, v532, v533, v534, v535) = (v561, v576, v551, v559, v560);
															continue 'l112;
														} else {
															(v538, v539) = (v560, v559);
															break 'b123;
														}
													} else {
														(v538, v539) = (v535, v534);
														break 'b123;
													}
												} else {
													(v538, v539) = (v535, v534);
													break 'b123;
												}
											}
											v540 = bic_r(v499, v538);
											v541 = any(&v540);
											if v541 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v507, v508) = (v539, v538);
												break 'b105;
											} else {
												(v507, v508) = (v539, v538);
												break 'b105;
											}
										}
									} else {
										(v507, v508) = (v411, v412);
										break 'b105;
									}
								}
								v509 = bsl_r(v500, splat(if false { u32::MAX } else { 0 }), v507);
								v510 = orr_r(v508, v500);
								(v277, v278) = (v510, v509);
								break 'b56;
							} else {
								(v277, v278) = (v412, v411);
								break 'b56;
							}
						} else {
							(v277, v278) = (v303, v302);
							break 'b56;
						}
					} else {
						(v277, v278) = (v222, splat(if false { u32::MAX } else { 0 }));
						break 'b56;
					}
				}
				v279 = bic_r(v194, v277);
				v280 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v281 = v280;
				v282 = and_r(v279, v281);
				v283 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v286 = bsl_r(v279, and_r(v280, ceq_r(v283, splat(a3 as u32))), v278);
				v96 = v286;
				break 'b11;
			} else {
				v96 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v96 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v96;
}

/// `ch_item_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb3d7e637b5912d1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v57: u32;
	let mut v62: bool;
	let mut v63: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: bool;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39, v40) = (v3, v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v44 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v44 == a3)) {
							v57 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((((v57 & 255u32)) == 255u32)) {
								v62 = if any(&v36) { true } else { v38 };
								v63 = orr_r(v39, v36);
								(v76, v77, v78) = (v63, v37, v62);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v69 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v74 = if any(&v36) { v37.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69)))) } else { v37 };
					(v76, v77, v78) = (v39, v74, v38);
					break 'b10;
				}
				v79 = bic_r(v36, v76);
				v80 = any(&v79);
				if v80 {
					v83 = if any(&v79) { v40.wrapping_add(1u32) } else { v40 };
					if v80 {
						if ((v83 < v33)) {
							(v36, v37, v38, v39, v40) = (v79, v77, v78, v76, v83);
							continue 'l3;
						} else {
							(v47, v48) = (v76, v78);
							break 'b4;
						}
					} else {
						(v47, v48) = (v76, v78);
						break 'b4;
					}
				} else {
					(v47, v48) = (v76, v78);
					break 'b4;
				}
			}
		} else {
			(v47, v48) = (v14, v18);
			break 'b4;
		}
	}
	v49 = bic_r(v3, v47);
	return (if any(&v49) { false } else { v48 });
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8e2c9212abc90c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, splat(0u32 as u32), v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(v42, v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, mul_r(splat(4u32 as u32), v42));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v120 = bsl_r(v89, add_r(v42, splat(1u32 as u32)), v42);
										(v41, v42, v43, v44, v45) = (v89, v120, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `blk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieba47f00976cca19(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<1>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebb2467fc0bafa47(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: u32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	'b4: {
		v1 = k;
		v4 = 0u32;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v19);
				if v24 {
					v27 = lda_u32(add64(a0, splat64(24u64 as u64)), v19);
					v29 = clt_r(v20, v27);
					v30 = and_r(v19, v29);
					v31 = any(&v30);
					if v31 {
						v38 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v20, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v30);
						v39 = bsl_r(v30, v38, v21);
						v41 = ceq_r(v39, splat(16u32 as u32));
						v42 = and_r(v30, v41);
						v43 = bic_r(v30, v41);
						v45 = bsl_r(v43, splat(0u32 as u32), bsl_r(v42, splat(1u32 as u32), v22));
						v47 = bsl_r(v30, add_r(v23, v45), v23);
						if v31 {
							v51 = bsl_r(v30, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21, v22, v23) = (v30, v51, v39, v45, v47);
							continue 'l3;
						} else {
							v17 = v47;
							break 'b4;
						}
					} else {
						v17 = v23;
						break 'b4;
					}
				} else {
					v17 = v23;
					break 'b4;
				}
			}
		} else {
			v15 = i7c85f44953c445eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v17 = splat(v15 as u32);
			break 'b4;
		}
	}
	return v17;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd0d4a33bc3a7ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v165: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v417: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v245: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v267: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v351: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v349: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: u32;
	let mut v406: u32;
	let mut v407: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v53 = (l64(a3)[first(&v5)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v5, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 41984);
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v5, v67);
		v69 = bic_r(v5, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words1(v65)[first(&v69)] as u32);
				v75 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(8u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				'b13: {
					v133 = lda_u32(v88, v130);
					v135 = lda_u32(add64(v88, splat64(4u64 as u64)), v130);
					v137 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v133));
					v139 = lda_u32(add64(v98, splat64(4u64 as u64)), v130);
					v140 = cgt_r(v137, v139);
					v141 = v140;
					v142 = bic_r(v130, v141);
					v144 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v135));
					v146 = lda_u32(add64(v98, splat64(0u64 as u64)), v142);
					v149 = orr_r(v140, cgt_r(v144, v146));
					v150 = and_r(v130, v149);
					v151 = bic_r(v130, v149);
					v152 = bsl_r(v150, splat(4u32 as u32), splat(0u32 as u32));
					v153 = any(&v151);
					if v153 {
						v157 = lda_u32(add64(v82, splat64(4u64 as u64)), v151);
						v158 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v157);
						v160 = lda_u32(add64(v82, splat64(0u64 as u64)), v151);
						v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v151, v59, v160);
						v162 = bsl_r(v151, splat(0u32 as u32), v152);
						(v167, v168, v169, v170, v171, v172, v173) = (v151, splat(0u32 as u32), v162, v35, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
						'l12: loop {
							v174 = any(&v167);
							if v174 {
								v177 = clt_r(v168, v133);
								v178 = and_r(v167, v177);
								v179 = any(&v178);
								if v179 {
									'b26: {
										v186 = lda_u32(add64(v158, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v168)), R([vdupq_n_u32(0); 1]))), v178);
										v187 = ceq_r(v186, splat(1u32 as u32));
										v188 = ceq_r(v186, splat(2u32 as u32));
										v189 = orr_r(v187, v188);
										v190 = ceq_r(v186, splat(3u32 as u32));
										v192 = orr_r(v189, v190);
										v193 = and_r(v178, v192);
										v194 = any(&v193);
										if v194 {
											v197 = add_r(v168, splat(1u32 as u32));
											v199 = cge_r(v197, v133);
											v200 = and_r(v193, v199);
											v201 = bsl_r(v200, splat(2u32 as u32), v169);
											v202 = orr_r(v170, v200);
											v203 = bic_r(v193, v202);
											v204 = bic_r(v203, v129);
											v205 = any(&v204);
											if v205 {
												'b33: {
													v223 = lda_u32(add64(v158, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v197)), R([vdupq_n_u32(0); 1]))), v204);
													v225 = bsl_r(v204, add_r(v168, splat(2u32 as u32)), v168);
													v226 = v190;
													v227 = and_r(v204, v226);
													v228 = bic_r(v204, v226);
													v229 = any(&v227);
													if v229 {
														v233 = ceq_r(v171, splat(0u32 as u32));
														v234 = and_r(v227, v233);
														v235 = bsl_r(v234, splat(3u32 as u32), v201);
														v236 = orr_r(v202, v234);
														v237 = bic_r(v227, v236);
														v238 = bic_r(v237, v129);
														v239 = any(&v238);
														if v239 {
															v248 = bsl_r(v238, sub_r(v171, splat(1u32 as u32)), v171);
															v250 = cge_r(v223, v135);
															v251 = and_r(v238, v250);
															v252 = bsl_r(v251, splat(4u32 as u32), v235);
															v253 = orr_r(v236, v251);
															v254 = bic_r(v238, v253);
															v255 = bic_r(v254, v129);
															v256 = any(&v255);
															if v256 {
																v262 = add64(v161, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1])));
																v263 = fla(cx.fp as u64 + 21248, 64);
																v267 = lda_u32(add64(v263, mul64(cat_w(v248, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v255);
																sta_u32(v262, v255, v267);
																(v242, v243, v244) = (v248, v252, v253);
																break 'b33;
															} else {
																(v242, v243, v244) = (v248, v252, v253);
																break 'b33;
															}
														} else {
															(v242, v243, v244) = (v171, v235, v236);
															break 'b33;
														}
													} else {
														(v242, v243, v244) = (v171, v201, v202);
														break 'b33;
													}
												}
												'b46: {
													v245 = any(&v228);
													if v245 {
														v272 = ceq_r(v242, splat(16u32 as u32));
														v273 = and_r(v228, v272);
														v274 = bsl_r(v273, splat(3u32 as u32), v243);
														v275 = orr_r(v244, v273);
														v276 = bic_r(v228, v275);
														v277 = bic_r(v276, v129);
														v278 = any(&v277);
														if v278 {
															v290 = and_r(v188, cge_r(v223, v135));
															v291 = and_r(v277, v290);
															v292 = bsl_r(v291, splat(4u32 as u32), v274);
															v293 = orr_r(v275, v291);
															v294 = bic_r(v277, v293);
															v295 = bic_r(v294, v129);
															v296 = any(&v295);
															if v296 {
																v299 = fla(cx.fp as u64 + 21248, 64);
																v302 = add64(v299, mul64(cat_w(v242, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v303 = v187;
																v304 = and_r(v295, v303);
																v305 = bic_r(v295, v303);
																v306 = bsl_r(v304, v223, v172);
																v311 = lda_u32(add64(v161, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v305);
																v312 = bsl_r(v305, v311, v306);
																sta_u32(v302, v295, v312);
																v315 = bsl_r(v295, add_r(v242, splat(1u32 as u32)), v242);
																(v281, v282, v283, v284) = (v293, v315, v292, v312);
																break 'b46;
															} else {
																(v281, v282, v283, v284) = (v293, v242, v292, v172);
																break 'b46;
															}
														} else {
															(v281, v282, v283, v284) = (v275, v242, v274, v172);
															break 'b46;
														}
													} else {
														(v281, v282, v283, v284) = (v244, v242, v243, v172);
														break 'b46;
													}
												}
												v285 = bic_r(v204, v281);
												v286 = bic_r(v285, v129);
												(v208, v209, v210, v211, v212, v213) = (v281, v286, v225, v282, v283, v284);
												break 'b26;
											} else {
												(v208, v209, v210, v211, v212, v213) = (v202, v35, v168, v171, v201, v172);
												break 'b26;
											}
										} else {
											(v208, v209, v210, v211, v212, v213) = (v170, v35, v168, v171, v169, v172);
											break 'b26;
										}
									}
									'b36: {
										v214 = bic_r(v178, v208);
										v215 = bic_r(v214, v209);
										v216 = bic_r(v215, v129);
										v217 = any(&v216);
										if v217 {
											'b43: {
												v319 = bsl_r(v216, add_r(v210, splat(1u32 as u32)), v210);
												v321 = ceq_r(v186, splat(19u32 as u32));
												v322 = and_r(v216, v321);
												v323 = bic_r(v216, v321);
												v324 = any(&v322);
												if v324 {
													v336 = ceq_r(v211, splat(0u32 as u32));
													v337 = and_r(v322, v336);
													v338 = bsl_r(v337, splat(3u32 as u32), v212);
													v339 = orr_r(v208, v337);
													v340 = bic_r(v322, v339);
													v341 = bic_r(v340, v209);
													v342 = bic_r(v341, v129);
													v343 = any(&v342);
													if v343 {
														v351 = fla(cx.fp as u64 + 21248, 64);
														v355 = add64(v351, mul64(cat_w(sub_r(v211, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v356 = lda_u32(v355, v342);
														v358 = ceq_r(v356, splat(0u32 as u32));
														v359 = and_r(v342, v358);
														v360 = bic_r(v342, v358);
														v362 = bsl_r(v360, splat(0u32 as u32), bsl_r(v359, splat(1u32 as u32), v173));
														sta_u32(v355, v342, v362);
														(v346, v347, v348) = (v338, v339, v362);
														break 'b43;
													} else {
														(v346, v347, v348) = (v338, v339, v173);
														break 'b43;
													}
												} else {
													(v346, v347, v348) = (v212, v208, v173);
													break 'b43;
												}
											}
											v349 = any(&v323);
											if v349 {
												'b55: {
													v366 = cge_r(v186, splat(4u32 as u32));
													v369 = and_r(v366, cle_r(v186, splat(18u32 as u32)));
													v370 = and_r(v323, v369);
													v371 = bic_r(v323, v369);
													v372 = any(&v370);
													if v372 {
														v376 = clt_r(v211, splat(2u32 as u32));
														v377 = and_r(v370, v376);
														v378 = bsl_r(v377, splat(3u32 as u32), v346);
														v379 = orr_r(v347, v377);
														v380 = bic_r(v370, v379);
														v381 = bic_r(v380, v209);
														v382 = bic_r(v381, v129);
														v383 = any(&v382);
														if v383 {
															v393 = bsl_r(v382, sub_r(v211, splat(1u32 as u32)), v211);
															v394 = fla(cx.fp as u64 + 21248, 64);
															v398 = add64(v394, mul64(cat_w(sub_r(v393, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v399 = lda_u32(v398, v382);
															v403 = lda_u32(add64(v394, mul64(cat_w(v393, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v382);
															v404 = (words1(v186)[first(&v382)] as u32);
															v405 = (words1(v399)[first(&v382)] as u32);
															v406 = (words1(v403)[first(&v382)] as u32);
															v407 = i79e0aa8681ae9cbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v382, v404, v405, v406);
															sta_u32(v398, v382, splat(v407 as u32));
															(v386, v387, v388) = (v378, v379, v393);
															break 'b55;
														} else {
															(v386, v387, v388) = (v378, v379, v211);
															break 'b55;
														}
													} else {
														(v386, v387, v388) = (v346, v347, v211);
														break 'b55;
													}
												}
												v389 = bsl_r(v371, splat(1u32 as u32), v386);
												v390 = orr_r(v387, v371);
												(v327, v328, v329, v330, v331) = (v390, v319, v389, v388, v348);
												break 'b36;
											} else {
												(v327, v328, v329, v330, v331) = (v347, v319, v346, v211, v348);
												break 'b36;
											}
										} else {
											(v327, v328, v329, v330, v331) = (v208, v210, v212, v211, v173);
											break 'b36;
										}
									}
									v332 = bic_r(v178, v327);
									v333 = bic_r(v332, v129);
									(v167, v168, v169, v170, v171, v172, v173) = (v333, v328, v329, v327, v330, v213, v331);
									continue 'l12;
								} else {
									v165 = v169;
									break 'b13;
								}
							} else {
								v165 = v169;
								break 'b13;
							}
						}
					} else {
						v165 = v152;
						break 'b13;
					}
				}
				if v131 {
					v412 = cne_r(v165, splat(0u32 as u32));
					v413 = and_r(v130, v412);
					v414 = any(&v413);
					if v414 {
						v417 = add64(v98, splat64(360u64 as u64));
						sta_u32(v417, v413, orr_r(splat(2147483648u32 as u32), v165));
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
		} else {
			return ;
		}
	} else {
		ibfef32a86032a9ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd74fa30b3f16fe(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v58: R<1>;
	'b3: {
		v0 = k;
		v8 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i754cb4f9a95f98c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v19 = fla(cx.fp as u64 + 7168, 24);
			cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
			break 'b3;
		} else {
			i18ee190b023909d2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, a1);
			v23 = fla(cx.fp as u64 + 7168, 24);
			cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v27 = fla(cx.fp as u64 + 817, 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 816, 56);
		v33 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i7e187cfbb64fca3d(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v44, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v46 = fla(cx.fp as u64 + 818, 56);
	v48 = if3a815ffd60d91b6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v48, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 3584, 56);
	cpy(at((cx.fp as u64 + 3584), iota(0), 56), at((cx.fp as u64 + 768), iota(0), 56), &v0, 56);
	return ;
}

/// `kept_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd7974c4a6defc4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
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
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v79: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v81: u32;
	let mut v87: R<1>;
	let mut v89: u64;
	let mut v90: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v103: u32;
	let mut v123: R<1>;
	let mut v130: R<1>;
	'b5: {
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
			'b6: {
				v32 = fla(cx.fp as u64 + 8192, 352);
				v33 = add64(a1, splat64(4u64 as u64));
				v34 = lda_u32(v33, v2);
				v35 = fla(cx.fp as u64 + 19456, 352);
				v36 = any(&v24);
				if v36 {
					iba0d62aab31416f9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v34, a2, a4);
					v43 = fla(cx.fp as u64 + 61440, 352);
					cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
					break 'b6;
				} else {
					icc5e465b57c84824(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v21, v34, a2, a4);
					v47 = fla(cx.fp as u64 + 61440, 352);
					cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 8192), iota(0), 352), at((cx.fp as u64 + 19456), iota(0), 352), &v2, 352);
			v51 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v32);
			(v53, v54, v55) = (v2, v51, splat(0u32 as u32));
			'l7: loop {
				v56 = any(&v53);
				if v56 {
					v59 = cne_r(v54, splat(4294967295u32 as u32));
					v60 = and_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						'b16: {
							v64 = i3fce0e8ef5a1e4c2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, a0, a1, v54);
							v66 = ceq_r(v64, R([vdupq_n_u32(0); 1]));
							v67 = and_r(v60, v66);
							v68 = bic_r(v60, v67);
							v69 = any(&v68);
							if v69 {
								'b19: {
									if ((a6 != 0u64)) {
										'b24: {
											if v69 {
												if ((0u32 < a3)) {
													v81 = 0u32;
													'l27: loop {
														v82 = add_r(a7, v55);
														v83 = lda_u32(v33, v68);
														v84 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, a0, v83, v54, splat(v81 as u32));
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, splat64(a6 as u64), v82, splat(v81 as u32), v84);
														if v69 {
															v103 = v81.wrapping_add(1u32);
															if v69 {
																if ((v103 < a3)) {
																	v81 = v103;
																	continue 'l27;
																} else {
																	break 'b24;
																}
															} else {
																break 'b24;
															}
														} else {
															break 'b24;
														}
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
										v87 = add_r(a7, v55);
										v89 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v90 = mul_r(splat(4u32 as u32), v87);
										{ let i = words1(v90); stj_u32(v68, a5, |j| ((0u64.wrapping_add((v89 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v68, splat64(a6 as u64), v87, a5);
										break 'b19;
									} else {
										break 'b19;
									}
								}
								'b28: {
									v79 = (a8 != 0u64);
									if v79 {
										v113 = bsl_r(v68, ceq_r(a5, splat(a10 as u32)), splat(if v79 { u32::MAX } else { 0 }));
										v116 = v113;
										break 'b28;
									} else {
										v116 = splat(if v79 { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								'b35: {
									v117 = v116;
									v118 = and_r(v68, v117);
									v119 = any(&v118);
									if v119 {
										v123 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v55)));
										{ let i = words1(v123); stj_u64(v118, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b35;
									} else {
										break 'b35;
									}
								}
								v130 = bsl_r(v68, add_r(v55, splat(1u32 as u32)), v55);
								v75 = v130;
								break 'b16;
							} else {
								v75 = v55;
								break 'b16;
							}
						}
						if v61 {
							v132 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v60, v32);
							v133 = bsl_r(v60, v132, v54);
							(v53, v54, v55) = (v60, v133, v75);
							continue 'l7;
						} else {
							v40 = v75;
							break 'b5;
						}
					} else {
						v40 = v55;
						break 'b5;
					}
				} else {
					v40 = v55;
					break 'b5;
				}
			}
		} else {
			v38 = i190d02292651c224(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, a2, a3, a4, a5, a6, a7, a8, a9, a10);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec286e9547e74b6a(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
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
				ic06cd8dc797a4801(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v83, v84);
				v99 = fla(cx.fp as u64 + 25088, 16);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), at((cx.fp as u64 + 25088), iota(0), 16), &v78, 16);
				break 'b5;
			} else {
				i53a8d9363bc5c550(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v78, v86, v90);
				v103 = (cx.fp as u64 + 25088);
				cpy(at((cx.fp as u64 + 13824), iota(0), 16), [(v103 as u64); 8], &v78, 16);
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

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec341529f74387f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec4756d892d8a9e2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i0f05bc7422ef5e39(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec5277ce88d7f548(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v36: R<1>;
	let mut v50: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v52: R<1>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = fla(cx.fp as u64 + 6400, 352);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla(cx.fp as u64 + 17664, 352);
	id75b24ca3b1c4dff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla(cx.fp as u64 + 59392, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 59392), iota(0), 352), &v3, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v3, 352);
	v26 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v64, a0, a1, v29, v48);
									v72 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v74 = bsl_r(v64, eq64(v68, v72), v49);
									v75 = bic_r(v64, v30);
									v76 = any(&v75);
									if v76 {
										v80 = bsl_r(v75, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v75, v80, v74);
										continue 'l7;
									} else {
										v52 = v74;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 1]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v83 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v83)))[last(&v58)] as u32));
								v86 = a3.wrapping_add(4u64);
								v87 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, 5u32);
								(((v86 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v87)))[last(&v58)] as u32));
								v90 = a3.wrapping_add(8u64);
								v91 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v58, a0, a1, v29, 6u32);
								(((v90 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v91)))[last(&v58)] as u32));
								v94 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v95 = orr_r(v30, v58);
								(v98, v99) = (v95, v94);
								break 'b17;
							} else {
								(v98, v99) = (v30, v31);
								break 'b17;
							}
						}
						v100 = bic_r(v41, v98);
						v101 = any(&v100);
						if v101 {
							v103 = ibf83b3efdbaf51e8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v100, v18);
							v104 = bsl_r(v100, v103, v29);
							(v28, v29, v30, v31) = (v100, v104, v98, v99);
							continue 'l1;
						} else {
							(v34, v35) = (v98, v99);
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
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

