//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_decode_in`, called.
pub(super) unsafe fn i6b0b2038ffe9c1af(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<2> {
	let mut v12: R<2>;
	let mut v18: R<2>;
	let mut v23: u8;
	let mut v25: bool;
	let mut v30: i64;
	let mut v43: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v65: R<2>;
	let mut v66: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v103: u8;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v169: u32;
	let mut v170: R<4>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v171: u64;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v199: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v161: u32;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v223: bool;
	let mut v230: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v288: u64;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v293: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v239: u64;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v248: R<4>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v259: u64;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v308: R<2>;
	let mut v304: bool;
	let mut v267: R<2>;
	let mut v316: bool;
	let mut v309: u64;
	let mut v310: u64;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v344: bool;
	let mut v407: R<4>;
	let mut v415: R<2>;
	let mut v416: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v326: u64;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v318: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v420: bool;
	let mut v413: bool;
	let mut v336: R<2>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v373: R<4>;
	let mut v374: u64;
	let mut v377: R<4>;
	let mut v380: u64;
	let mut v383: R<4>;
	let mut v384: u64;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v437: R<4>;
	let mut v438: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v453: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v391: R<4>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v514: u32;
	let mut v536: bool;
	let mut v475: bool;
	let mut v515: u64;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v523: u32;
	let mut v549: R<4>;
	let mut v551: R<4>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: i64;
	let mut v487: u64;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v565: u64;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v494: R<4>;
	let mut v576: R<4>;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v23 = 0u8;
		v25 = false;
		v30 = 0i64;
		v43 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v12, 24);
		{ let i = words2(iota(0)); stj_u64(v12, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words2(iota(0)); stj_u32(v12, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v48 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words2(iota(0)); stj_u32(v12, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v50 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words2(iota(0)); stj_u8(v12, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v52 = add64(v43, splat64(8u64 as u64));
		v53 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v54 = add64(v43, splat64(12u64 as u64));
		v55 = ld_u32(((cx.fp as u64 + 1280).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v57 = cge_r(v53, v55);
		v58 = and_r(v12, v57);
		v59 = any(&v58);
		if v59 {
			{ let i = words2(iota(0)); stj_u8(v58, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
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
			{ let i = words2(iota(0)); stj_u32(v67, add_r(v71, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v76 = lda_u8(add64(v70, cat_w(v71, R([vdupq_n_u32(0); 2]))), v67);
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
					{ let i = words2(iota(0)); stj_u8(v92, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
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
					{ let i = words2(iota(0)); stj_u32(v104, add_r(v108, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v113 = lda_u8(add64(v107, cat_w(v108, R([vdupq_n_u32(0); 2]))), v104);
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
				i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, a0);
				v120 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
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
								{ let i = words2(iota(0)); stj_u8(v132, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1280).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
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
								{ let i = words2(iota(0)); stj_u32(v145, add_r(v149, splat(1u32 as u32)), |j| (((cx.fp as u64 + 1280).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
								v154 = lda_u8(add64(v148, cat_w(v149, R([vdupq_n_u32(0); 2]))), v145);
								v155 = bsl_r(v145, v154, v144);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v144;
								break 'b33;
							}
						}
						(((v127 as u64)) as *mut u8).write_unaligned((words2(v158)[last(&v85)] as u8));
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
						v175 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
						v177 = v175;
						v179 = shr64(v177, (1u64 as u32) % 64);
						v184 = bsl_w(v85, eor_r(v179, sub64(R([vdupq_n_u32(0); 4]), and_r(v177, splat64(1u64 as u64)))), v170);
						(((v174 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(v184)))[last(&v85)] as i32));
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
			v188 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v85, v43);
			v189 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v191 = ceq_r(v189, R([vdupq_n_u32(0); 2]));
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
									v234 = lt64(cat_w(v228, R([vdupq_n_u32(0); 2])), v188);
									v235 = and_r(v227, v234);
									v236 = any(&v235);
									if v236 {
										v239 = a0.wrapping_add(1360u64);
										v242 = add64(splat64(v239 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
										v243 = add64(v242, splat64(0u64 as u64));
										v244 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v235, v43);
										v246 = v244;
										v248 = shr64(v246, (1u64 as u32) % 64);
										v253 = bsl_w(v235, eor_r(v248, sub64(R([vdupq_n_u32(0); 4]), and_r(v246, splat64(1u64 as u64)))), v229);
										{ let i = words2(v228); stj_u64(v235, v253, |j| ((0u64.wrapping_add((v239 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v255 = add64(v242, splat64(8u64 as u64));
										v256 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v235, v43);
										{ let i = words2(v228); stj_u64(v235, v256, |j| ((0u64.wrapping_add((v239 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v259 = a0.wrapping_add(16u64);
										v260 = add_r(v228, splat(1u32 as u32));
										(((v259 as u64)) as *mut u64).write_unaligned((l64(cat_w(v260, R([vdupq_n_u32(0); 2])))[last(&v235)] as u64));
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
									v289 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v272, v43);
									v291 = v289;
									v293 = shr64(v291, (1u64 as u32) % 64);
									(((v288 as u64)) as *mut i64).write_unaligned((l64(eor_r(v293, sub64(R([vdupq_n_u32(0); 4]), and_r(v291, splat64(1u64 as u64)))))[last(&v272)] as i64));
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
														{ let i = words2(v315); stj_u32(v322, splat(0u32 as u32), |j| ((0u64.wrapping_add((v326 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
													v357 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v353, v43);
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
														v373 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v369, v43);
														v374 = a0.wrapping_add(2384u64);
														v377 = add64(splat64(v374 as u64), mul64(v359, splat64(4u64 as u64)));
														sta_u32(v377, v369, (lo::<2, 4>(v373)));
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
													v433 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v429, v43);
													v434 = v433;
													v435 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v429, v43);
													v437 = v434;
													v438 = ge64s(v437, splat64((0i64 as i64) as u64));
													v442 = bsl_r(v429, and_r(v438, lt64(v437, splat64(4294967296u64 as u64))), v417);
													v444 = ceq_r(v442, R([vdupq_n_u32(0); 2]));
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
											v459 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v462 = orr_r(v456, ceq_r(v459, R([vdupq_n_u32(0); 2])));
											v463 = and_r(v424, v462);
											v464 = bsl_r(v463, splat(if false { u32::MAX } else { 0 }), v423);
											v465 = orr_r(v422, v463);
											v466 = bic_r(v424, v465);
											v467 = any(&v466);
											if v467 {
												i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v466, a0);
												(v473, v474) = (v466, splat64(0u64 as u64));
												'l113: loop {
													v475 = any(&v473);
													if v475 {
														v478 = lt64(v474, v188);
														v479 = and_r(v473, v478);
														v480 = any(&v479);
														if v480 {
															v483 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, v407);
															v484 = v483;
															v485 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, v407);
															v486 = (l64(v484)[first(&v479)] as i64);
															v487 = (l64(v485)[first(&v479)] as u64);
															ie95776bb3ff20bf2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v479, a0, v486, v487);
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
															v549 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v545, v43);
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
																v569 = i1509971fc09388d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v561, v43);
																sta_u32(v568, v561, (lo::<2, 4>(v569)));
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
				v280 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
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

/// `k0_index_one`, called.
pub(super) unsafe fn i6b18ad3718785173(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	v23 = (((v11 as u64)) as *const u64).read_unaligned();
	v25 = ((v23 as u32)).wrapping_add(32u32);
	v26 = (cx.fp as u64 + 1024);
	core::ptr::write_bytes((v26 as u64) as *mut u8, 0, 16);
	(((v26 as u64)) as *mut u32).write_unaligned(0u32);
	v29 = (cx.fp as u64 + 1028);
	(((v29 as u64)) as *mut u32).write_unaligned(0u32);
	v31 = (cx.fp as u64 + 1032);
	(((v31 as u64)) as *mut u32).write_unaligned(0u32);
	v33 = (cx.fp as u64 + 1036);
	(((v33 as u64)) as *mut u32).write_unaligned(0u32);
	v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v38 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v37, 0u32, v26);
	v39 = v22.wrapping_sub(1u32);
	v40 = and_r(v38, splat(v39 as u32));
	(v42, v43, v44, v45) = (v1, v40, splat(v5 as u32), v4);
	'l4: loop {
		v47 = a0.wrapping_add(((v25 as u64)));
		v48 = mul_r(splat(4u32 as u32), v43);
		v51 = { let a = at(0u64.wrapping_add((v47 as u64)), v48, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a1); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
		v52 = bsl_r(v42, v51, v44);
		v54 = ceq_r(v52, splat(0u32 as u32));
		v55 = and_r(v42, v54);
		v56 = orr_r(v45, v55);
		v57 = bic_r(v42, v56);
		v58 = any(&v57);
		if v58 {
			v62 = bsl_r(v57, and_r(add_r(v43, splat(1u32 as u32)), splat(v39 as u32)), v43);
			if v58 {
				(v42, v43, v44, v45) = (v57, v62, v52, v56);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe fn i6b2f8ae0bff49c8f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ib3e2c9c208c8fbb3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7078268262558eac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_encplan_items_inner`, called.
pub(super) unsafe fn i6b4309085a198dc9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: R<2>;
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
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i1060c7466e9fff3f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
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

/// `order_seal_items_n`, called.
pub(super) unsafe fn i6b4a0158c42a3993(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a3)[first(&v0)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = fla(cx.fp as u64 + 7424, 144);
				v22 = fla(cx.fp as u64 + 12032, 144);
				v23 = any(&v13);
				if v23 {
					if11b99370ec6e953(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v30 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v10, a1, a2);
					v34 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v39 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v40 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v39 as u32));
			v41 = fla(cx.fp as u64 + 7560, 144);
			v42 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
			v43 = v42;
			v44 = bic_r(v0, v43);
			v45 = bsl_r(v44, splat(1u32 as u32), splat(0u32 as u32));
			v27 = v45;
			break 'b5;
		} else {
			v25 = ice5524ba69dfb968(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, v14, a4, a5);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `own_get`, called.
pub(super) unsafe fn i6b4efcad0fc6ec8d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = icabb7bf8d13ce2a7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i38ba5c14884cd26d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i6b50cbce2504a01b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `ch_negates_own`, called.
pub(super) unsafe fn i6b8c6bbf330ee88f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v65: R<2>;
	let mut v88: u32;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: bool;
	let mut v81: bool;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v70: bool;
	let mut v71: R<2>;
	let mut v102: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49, v50) = (v3, v39, v18, v8, 0u32);
			'l3: loop {
				'b12: {
					'b9: {
						v54 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v58 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((((v58.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v58 & 255u32)) == 255u32)) {
								'b13: {
									if ((v54 == v32)) {
										break 'b13;
									} else {
										v81 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, a0, a1, a2, v54, v32);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v70 = if any(&v46) { true } else { v48 };
								v71 = orr_r(v49, v46);
								(v95, v96, v97) = (v71, v47, v70);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v93 = if any(&v46) { v47.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88)))) } else { v47 };
					(v95, v96, v97) = (v49, v93, v48);
					break 'b12;
				}
				v98 = bic_r(v46, v95);
				v99 = any(&v98);
				if v99 {
					v102 = if any(&v98) { v50.wrapping_add(1u32) } else { v50 };
					if v99 {
						if ((v102 < v43)) {
							(v46, v47, v48, v49, v50) = (v98, v96, v97, v95, v102);
							continue 'l3;
						} else {
							(v63, v64) = (v95, v97);
							break 'b4;
						}
					} else {
						(v63, v64) = (v95, v97);
						break 'b4;
					}
				} else {
					(v63, v64) = (v95, v97);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v8, v18);
			break 'b4;
		}
	}
	v65 = bic_r(v3, v63);
	return (if any(&v65) { false } else { v64 });
}

/// `merge_places_items_inner`, called.
pub(super) unsafe fn i6bb970bb5722695c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: R<2>;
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
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i726148ba28e8d808(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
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

/// `wave_filter_count_items_inner`, called.
pub(super) unsafe fn i6bcbff0181961b05(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words2(v169)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibdb6c0ea936ca90e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe fn i6be35ae8bb342035(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ia8d5a36cddb32a8e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v24 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, splat(v28 as u32));
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `enc_rel`, called.
pub(super) unsafe fn i6bf9a12ce3f51c76(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v20: R<2>;
	let mut v26: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v28: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: u8;
	let mut v64: R<2>;
	let mut v69: u32;
	let mut v71: R<2>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v13 = ceq_r(a2, splat(0u32 as u32));
		v14 = and_r(v2, v13);
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v22, v23, v24, v25) = (v15, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v26 = any(&v22);
					if v26 {
						v38 = clt_r(a1, splat(8u32 as u32));
						v39 = and_r(v22, v38);
						v40 = bic_r(v22, v38);
						v42 = bsl_r(v40, splat(8u32 as u32), bsl_r(v39, a1, v24));
						v44 = clt_r(v23, v42);
						v45 = and_r(v22, v44);
						v46 = any(&v45);
						if v46 {
							v49 = v25;
							v50 = bic_r(v45, v49);
							v51 = add_r(splat(48u32 as u32), v23);
							v54 = ld_u8(base_on(&v50, 0u64.wrapping_add((a0 as u64))), ix_on(v50, v51), 1);
							v58 = bsl_r(v45, orr_r(v25, ceq_r(v54, a2)), v25);
							v59 = bic_r(v45, v14);
							v60 = any(&v59);
							if v60 {
								v64 = bsl_r(v59, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25) = (v59, v64, v42, v58);
								continue 'l3;
							} else {
								v28 = v58;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				'b14: {
					v30 = ceq_r(v28, R([vdupq_n_u32(0); 2]));
					v31 = bic_r(v15, v30);
					v33 = (((base_on(&v31, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v33 as u32)) == 0u32)) {
						v69 = 1u32;
						break 'b14;
					} else {
						v69 = 0u32;
						break 'b14;
					}
				}
				v71 = bsl_r(v15, bsl_r(v31, splat(v69 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v20 = v71;
				break 'b4;
			}
		} else {
			v20 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v20;
}

/// `wave_head_claim`'s chunk of every lane.
pub(super) unsafe fn i6c1ebe61a09c67ff(cx: Cx) {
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
	i3761b83c1c3d15e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_commit_commit_items_inner`, called.
pub(super) unsafe fn i6c2bd8851cbb8f58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib8f258f2d3bf21be(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `chains_scan_inner`, called.
pub(super) unsafe fn i6c344a499cd0ac4d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v197: R<2>;
	let mut v202: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v206: R<2>;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v307: bool;
	let mut v270: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v343: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	v13 = k;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 42496);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words2(v70)[first(&v74)] as u32);
				v80 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v74);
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
				v139 = lda_u32(add64(v87, splat64(40u64 as u64)), v135);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v139);
				v141 = ie3a1eb750193272e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, splat64(v64 as u64), v93);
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
								v168 = lda_u32(add64(v140, cat_w(add_r(v164, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v172 = lda_u32(add64(v140, cat_w(add_r(v164, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v174 = bsl_r(v159, add_r(v146, v168), v146);
								v177 = lda_u32(add64(v140, cat_w(v164, R([vdupq_n_u32(0); 2]))), v159);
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
								v230 = clt_r(v201, mul_r(splat(2u32 as u32), v152));
								v231 = and_r(v200, v230);
								v232 = any(&v231);
								if v232 {
									v236 = bsl_r(v231, mul_r(v201, splat(2u32 as u32)), v201);
									v237 = bic_r(v231, v134);
									(v200, v201) = (v237, v236);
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
						v218 = cat_w(v217, R([vdupq_n_u32(0); 2]));
						v219 = (l64(v103)[first(&v135)] as u64);
						v220 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v219, 10u32, v218);
						v222 = ceq_r(v220, R([vdupq_n_u32(0); 2]));
						v223 = and_r(v135, v222);
						v224 = orr_r(v134, v223);
						v225 = bic_r(v135, v224);
						v226 = any(&v225);
						if v226 {
							(v242, v243, v244, v245) = (v225, splat(0u32 as u32), splat(0u32 as u32), v215);
							'l26: loop {
								'b31: {
									v246 = any(&v242);
									if v246 {
										v249 = clt_r(v243, v141);
										v250 = and_r(v242, v249);
										v251 = any(&v250);
										if v251 {
											v255 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v243));
											v257 = add64(v140, cat_w(v255, R([vdupq_n_u32(0); 2])));
											v258 = lda_u32(v257, v250);
											v262 = lda_u32(add64(v140, cat_w(add_r(v255, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v250);
											sta_u32(v257, v250, v244);
											(v266, v267, v268, v269) = (v250, splat(0u32 as u32), v244, v245);
											'l32: loop {
												'b42: {
													v270 = any(&v266);
													if v270 {
														v278 = clt_r(v267, v262);
														v279 = and_r(v266, v278);
														v280 = any(&v279);
														if v280 {
															sta_u32(add64(v140, cat_w(add_r(v210, mul_r(splat(4u32 as u32), v268)), R([vdupq_n_u32(0); 2]))), v279, v269);
															v289 = bsl_r(v279, add_r(v268, splat(1u32 as u32)), v268);
															v292 = bsl_r(v279, add_r(v269, mul_r(splat(4u32 as u32), v258)), v269);
															v293 = bic_r(v279, v224);
															v294 = any(&v293);
															if v294 {
																v298 = bsl_r(v293, add_r(v267, splat(1u32 as u32)), v267);
																(v266, v267, v268, v269) = (v293, v298, v289, v292);
																continue 'l32;
															} else {
																(v272, v273) = (v289, v292);
																break 'b42;
															}
														} else {
															(v272, v273) = (v268, v269);
															break 'b42;
														}
													} else {
														(v272, v273) = (v268, v269);
														break 'b42;
													}
												}
												v274 = bic_r(v250, v224);
												v275 = any(&v274);
												if v275 {
													v302 = bsl_r(v274, add_r(v243, splat(1u32 as u32)), v243);
													(v242, v243, v244, v245) = (v274, v302, v272, v273);
													continue 'l26;
												} else {
													(v305, v306) = (v225, splat(0u32 as u32));
													break 'b31;
												}
											}
										} else {
											(v305, v306) = (v225, splat(0u32 as u32));
											break 'b31;
										}
									} else {
										(v305, v306) = (v225, splat(0u32 as u32));
										break 'b31;
									}
								}
								'l31: loop {
									'b39: {
										v307 = any(&v305);
										if v307 {
											v328 = clt_r(v306, mul_r(splat(2u32 as u32), v201));
											v329 = and_r(v305, v328);
											v330 = any(&v329);
											if v330 {
												sta_u32(add64(v140, cat_w(add_r(v208, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 2]))), v329, splat(0u32 as u32));
												v338 = bic_r(v329, v224);
												v339 = any(&v338);
												if v339 {
													v343 = bsl_r(v338, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306) = (v338, v343);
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
		i89d59f5587862063(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `delta_start`, called.
pub(super) unsafe fn i6ca5b742c39cf374(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v36: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, v28);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 2]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = i6336cf74805ee103(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v54, v47);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i5c89057480834200(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v16, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `consolidate_encsum_items_inner`, called.
pub(super) unsafe fn i6cbc27979bbe2e1b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: R<2>;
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
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i55d17627e5cbcc98(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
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

