//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn if26fd164400c641d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ia133a6fe1bcf2596(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `sk_atomic_less`, called.
pub(super) unsafe extern "C" fn if29051834e96d3b0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let mut b = bits(&v14); let mut o = [0; 8]; if b != 0 { let a = l64(a0); let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `blk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if29bf7ac1a461212(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<4>;
	let mut v131: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<4>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<4>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<4>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<4>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<4>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<4>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<4>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<4>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<4>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<4>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<4>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<4>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<4>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<4>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<4>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v432: R<4>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<4>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<4>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v482: R<4>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<4>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v532: R<4>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<4>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<4>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<4>;
	let mut v574: u32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v582: R<4>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<4>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = ia6fe039ff9eeefd2(cx, fp.wrapping_add(6656), v21[0], v21[1], v48, a1[0], a1[1]);
		v93 = lda_u64_o(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<2, 4>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<2, 4>(v93)), R([vdupq_n_u32(0); 2])));
}

/// `merge_sort_items`'s chunk of every lane.
pub(super) unsafe fn if2abbc0fe786e76a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ia318f1bbaf8a9ec4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `probe_next`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if2f5c24f6bbdbd58(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v134: R<2>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v212: bool;
	let mut v429: R<2>;
	let mut v166: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v222: R<2>;
	let mut v242: R<2>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v255: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v297: R<2>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v266: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v354: R<2>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v364: R<2>;
	let mut v370: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v386: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v400: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v415: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v23 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v23 as u32));
			'l3: loop {
				(v47, v48, v49) = (v43, v44, v45);
				'l5: loop {
					'b10: {
						v50 = any(&v47);
						if v50 {
							v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v57 = ceq_r(v56, splat(3u32 as u32));
							v58 = v57;
							v59 = and_r(v47, v58);
							v60 = add64(a0, splat64(328u64 as u64));
							v61 = lda_u32(v60, v59);
							v64 = and_r(v57, cne_r(v61, splat(0u32 as u32)));
							v65 = and_r(v47, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v60, v65);
									v70 = sub_r(v69, splat(1u32 as u32));
									v71 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u32(add64(v71, splat64(44u64 as u64)), v65);
									v74 = add_r(v73, v70);
									v75 = lda_u64(v71, v65);
									v77 = lda_u64(add64(a0, splat64(344u64 as u64)), v65);
									v83 = lda_u32(add64(v75, add64(v77, cat_w(mul_r(splat(4u32 as u32), v70), R([vdupq_n_u32(0); 2])))), v65);
									sta_u32(v60, v65, v83);
									v86 = lda_u32(add64(a0, splat64(304u64 as u64)), v65);
									v87 = i903fa23ba03e7611(cx, fp.wrapping_add(1536), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], v71[0], v71[1], v71[2], v71[3], v74[0], v74[1], v86[0], v86[1]);
									v88 = cne_r(v87, splat((0i64 as i32) as u32));
									v89 = v88;
									v90 = bic_r(v65, v89);
									v91 = any(&v90);
									if v91 {
										'b20: {
											v94 = fla((fp as u64).wrapping_add(1792), 80);
											cpy(at((fp as u64).wrapping_add(1792), iota(0), 80), l64(v71), &v90, 80);
											v96 = add64(a0, splat64(352u64 as u64));
											v97 = lda_u32(v96, v90);
											v98 = cne_r(v97, splat(4294967295u32 as u32));
											v99 = v98;
											v100 = and_r(v90, v99);
											v101 = any(&v100);
											if v101 {
												v111 = lda_u32(v96, v100);
												v112 = i38fd34070b408a98(cx, fp.wrapping_add(5120), v100[0], v100[1], v94[0], v94[1], v94[2], v94[3], v74[0], v74[1], v111[0], v111[1]);
												v114 = lda_u64(add64(a0, splat64(360u64 as u64)), v100);
												v116 = bsl_r(v100, ge64s(v112, v114), v98);
												v119 = v116;
												break 'b20;
											} else {
												v119 = v98;
												break 'b20;
											}
										}
										v120 = bsl_r(v90, v119, v88);
										v104 = v120;
										break 'b17;
									} else {
										v104 = v88;
										break 'b17;
									}
								}
								'b29: {
									v105 = v104;
									v106 = and_r(v65, v105);
									v107 = bic_r(v65, v106);
									v108 = bic_r(v107, v48);
									v109 = any(&v108);
									if v109 {
										'b35: {
											v123 = lda_u32(add64(a0, splat64(308u64 as u64)), v108);
											v125 = lda_u32(add64(a0, splat64(312u64 as u64)), v108);
											v126 = i9cbcbf20b989c89f(cx, fp.wrapping_add(1536), v108[0], v108[1], a0[0], a0[1], a0[2], a0[3], v123[0], v123[1], v125[0], v125[1], v71[0], v71[1], v71[2], v71[3], v74[0], v74[1]);
											v127 = v126;
											v128 = and_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												'b40: {
													v137 = lda_u64(add64(v71, splat64(72u64 as u64)), v128);
													v139 = ne64(v137, splat64(0u64 as u64));
													v140 = and_r(v128, v139);
													v141 = any(&v140);
													if v141 {
														{ let mut b = bits(&v140); if b != 0 { let a = l64(add64(v137, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b40;
													} else {
														break 'b40;
													}
												}
												v154 = bsl_r(v128, v74, v49);
												v155 = orr_r(v48, v128);
												(v144, v145) = (v155, v154);
												break 'b35;
											} else {
												(v144, v145) = (v48, v49);
												break 'b35;
											}
										}
										v146 = bic_r(v108, v106);
										v147 = bic_r(v146, v144);
										v148 = any(&v147);
										if v148 {
											v158 = lda_u64(add64(v71, splat64(72u64 as u64)), v147);
											v160 = ne64(v158, splat64(0u64 as u64));
											v161 = and_r(v147, v160);
											v162 = any(&v161);
											if v162 {
												{ let mut b = bits(&v161); if b != 0 { let a = l64(add64(v158, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
												(v132, v133) = (v144, v145);
												break 'b29;
											} else {
												(v132, v133) = (v144, v145);
												break 'b29;
											}
										} else {
											(v132, v133) = (v144, v145);
											break 'b29;
										}
									} else {
										(v132, v133) = (v48, v49);
										break 'b29;
									}
								}
								v134 = bic_r(v65, v132);
								(v47, v48, v49) = (v134, v132, v133);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b19: {
						v52 = bic_r(v43, v48);
						v53 = any(&v52);
						if v53 {
							(v176, v177, v178) = (v52, v48, v49);
							'l18: loop {
								'b32: {
									v179 = any(&v176);
									if v179 {
										v184 = add64(a0, splat64(328u64 as u64));
										v185 = lda_u32(v184, v176);
										v186 = add64(a0, splat64(332u64 as u64));
										v187 = lda_u32(v186, v176);
										v189 = clt_r(v185, v187);
										v190 = and_r(v176, v189);
										v191 = any(&v190);
										if v191 {
											'b43: {
												v194 = add64(a0, splat64(320u64 as u64));
												v195 = lda_u32(v194, v190);
												v197 = ceq_r(v195, splat(1u32 as u32));
												v198 = and_r(v190, v197);
												v199 = bic_r(v190, v197);
												v200 = any(&v198);
												if v200 {
													v204 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
													v206 = lda_u32(add64(a0, splat64(324u64 as u64)), v198);
													v207 = lda_u32(v184, v198);
													v208 = iaeede52f6f082738(cx, fp.wrapping_add(1536), v198[0], v198[1], v204[0], v204[1], v204[2], v204[3], 0u32, v206[0], v206[1], v207[0], v207[1]);
													v211 = v208;
													break 'b43;
												} else {
													v211 = splat(v23 as u32);
													break 'b43;
												}
											}
											'b52: {
												v212 = any(&v199);
												if v212 {
													'b53: {
														v214 = lda_u32(v194, v199);
														v216 = ceq_r(v214, splat(4u32 as u32));
														v217 = and_r(v199, v216);
														v218 = bic_r(v199, v216);
														v219 = any(&v217);
														if v219 {
															v242 = lda_u32(v184, v217);
															v244 = lda_u64(add64(a0, splat64(184u64 as u64)), v217);
															v246 = lda_u32(add64(a0, splat64(340u64 as u64)), v217);
															v251 = lda_u32(add64(v244, cat_w(add_r(v246, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 2]))), v217);
															v254 = v251;
															break 'b53;
														} else {
															v254 = splat(v23 as u32);
															break 'b53;
														}
													}
													'b63: {
														v255 = any(&v218);
														if v255 {
															'b65: {
																v257 = lda_u32(v194, v218);
																v259 = ceq_r(v257, splat(5u32 as u32));
																v260 = and_r(v218, v259);
																v261 = bic_r(v218, v259);
																v262 = any(&v260);
																if v262 {
																	v268 = add64(a0, splat64(184u64 as u64));
																	v270 = lda_u32(add64(v268, splat64(44u64 as u64)), v260);
																	v272 = lda_u64(add64(v268, splat64(32u64 as u64)), v260);
																	v274 = lda_u32(add64(a0, splat64(340u64 as u64)), v260);
																	v276 = add64(v272, cat_w(v274, R([vdupq_n_u32(0); 2])));
																	v277 = lda_u32(v184, v260);
																	v278 = i9d95321c1ed2d317(cx, fp.wrapping_add(1536), v260[0], v260[1], v276[0], v276[1], v276[2], v276[3], v277[0], v277[1]);
																	v280 = add_r(v270, (lo::<2, 4>(v278)));
																	v283 = v280;
																	break 'b65;
																} else {
																	v283 = splat(v23 as u32);
																	break 'b65;
																}
															}
															v284 = lda_u32(v184, v261);
															v286 = bsl_r(v218, bsl_r(v261, v284, v283), v254);
															v265 = v286;
															break 'b63;
														} else {
															v265 = v254;
															break 'b63;
														}
													}
													v266 = bsl_r(v199, v265, v211);
													v222 = v266;
													break 'b52;
												} else {
													v222 = v211;
													break 'b52;
												}
											}
											'b60: {
												v223 = lda_u32(v184, v190);
												sta_u32(v184, v190, add_r(v223, splat(1u32 as u32)));
												v226 = add64(a0, splat64(184u64 as u64));
												v228 = lda_u32(add64(v226, splat64(44u64 as u64)), v190);
												v229 = clt_r(v222, v228);
												v230 = v229;
												v231 = bic_r(v190, v230);
												v233 = lda_u32(add64(v226, splat64(48u64 as u64)), v231);
												v236 = orr_r(v229, cge_r(v222, v233));
												v237 = and_r(v190, v236);
												v238 = bic_r(v190, v237);
												v239 = bic_r(v238, v177);
												v240 = any(&v239);
												if v240 {
													'b64: {
														v288 = lda_u32(v194, v239);
														v289 = ceq_r(v288, splat(0u32 as u32));
														v290 = v289;
														v291 = and_r(v239, v290);
														v292 = any(&v291);
														if v292 {
															v300 = lda_u32(add64(a0, splat64(336u64 as u64)), v291);
															v301 = i903fa23ba03e7611(cx, fp.wrapping_add(1536), v291[0], v291[1], a0[0], a0[1], a0[2], a0[3], v226[0], v226[1], v226[2], v226[3], v222[0], v222[1], v300[0], v300[1]);
															v303 = bsl_r(v291, cne_r(v301, splat((0i64 as i32) as u32)), v289);
															v306 = v303;
															break 'b64;
														} else {
															v306 = v289;
															break 'b64;
														}
													}
													'b68: {
														v307 = v306;
														v308 = and_r(v239, v307);
														v309 = any(&v308);
														if v309 {
															v311 = lda_u32(v186, v308);
															sta_u32(v184, v308, v311);
															v313 = orr_r(v237, v308);
															v316 = v313;
															break 'b68;
														} else {
															v316 = v237;
															break 'b68;
														}
													}
													v317 = bic_r(v239, v316);
													v318 = bic_r(v317, v177);
													v319 = any(&v318);
													if v319 {
														'b75: {
															v322 = lda_u32(add64(a0, splat64(304u64 as u64)), v318);
															v323 = i903fa23ba03e7611(cx, fp.wrapping_add(1536), v318[0], v318[1], a0[0], a0[1], a0[2], a0[3], v226[0], v226[1], v226[2], v226[3], v222[0], v222[1], v322[0], v322[1]);
															v324 = cne_r(v323, splat((0i64 as i32) as u32));
															v325 = v324;
															v326 = bic_r(v318, v325);
															v327 = any(&v326);
															if v327 {
																'b76: {
																	v330 = fla((fp as u64).wrapping_add(1792), 80);
																	cpy(at((fp as u64).wrapping_add(1792), iota(0), 80), l64(v226), &v326, 80);
																	v332 = add64(a0, splat64(352u64 as u64));
																	v333 = lda_u32(v332, v326);
																	v334 = cne_r(v333, splat(4294967295u32 as u32));
																	v335 = v334;
																	v336 = and_r(v326, v335);
																	v337 = any(&v336);
																	if v337 {
																		v345 = lda_u32(v332, v336);
																		v346 = i38fd34070b408a98(cx, fp.wrapping_add(5120), v336[0], v336[1], v330[0], v330[1], v330[2], v330[3], v222[0], v222[1], v345[0], v345[1]);
																		v348 = lda_u64(add64(a0, splat64(360u64 as u64)), v336);
																		v350 = bsl_r(v336, ge64s(v346, v348), v334);
																		v353 = v350;
																		break 'b76;
																	} else {
																		v353 = v334;
																		break 'b76;
																	}
																}
																v354 = bsl_r(v326, v353, v324);
																v340 = v354;
																break 'b75;
															} else {
																v340 = v324;
																break 'b75;
															}
														}
														'b81: {
															v341 = v340;
															v342 = and_r(v318, v341);
															v343 = any(&v342);
															if v343 {
																'b82: {
																	v357 = lda_u64(add64(v226, splat64(72u64 as u64)), v342);
																	v359 = ne64(v357, splat64(0u64 as u64));
																	v360 = and_r(v342, v359);
																	v361 = any(&v360);
																	if v361 {
																		{ let mut b = bits(&v360); if b != 0 { let a = l64(add64(v357, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b82;
																	} else {
																		break 'b82;
																	}
																}
																v373 = orr_r(v316, v342);
																v364 = v373;
																break 'b81;
															} else {
																v364 = v316;
																break 'b81;
															}
														}
														v365 = bic_r(v318, v364);
														v366 = bic_r(v365, v177);
														v367 = any(&v366);
														if v367 {
															'b89: {
																v376 = lda_u32(add64(a0, splat64(308u64 as u64)), v366);
																v378 = lda_u32(add64(a0, splat64(312u64 as u64)), v366);
																v379 = i9cbcbf20b989c89f(cx, fp.wrapping_add(1536), v366[0], v366[1], a0[0], a0[1], a0[2], a0[3], v376[0], v376[1], v378[0], v378[1], v226[0], v226[1], v226[2], v226[3], v222[0], v222[1]);
																v380 = v379;
																v381 = and_r(v366, v380);
																v382 = any(&v381);
																if v382 {
																	'b90: {
																		v386 = lda_u64(add64(v226, splat64(72u64 as u64)), v381);
																		v388 = ne64(v386, splat64(0u64 as u64));
																		v389 = and_r(v381, v388);
																		v390 = any(&v389);
																		if v390 {
																			{ let mut b = bits(&v389); if b != 0 { let a = l64(add64(v386, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b90;
																		} else {
																			break 'b90;
																		}
																	}
																	v403 = bsl_r(v381, v222, v178);
																	v404 = orr_r(v177, v381);
																	(v393, v394) = (v404, v403);
																	break 'b89;
																} else {
																	(v393, v394) = (v177, v178);
																	break 'b89;
																}
															}
															v395 = bic_r(v366, v364);
															v396 = bic_r(v395, v393);
															v397 = any(&v396);
															if v397 {
																v407 = lda_u64(add64(v226, splat64(72u64 as u64)), v396);
																v409 = ne64(v407, splat64(0u64 as u64));
																v410 = and_r(v396, v409);
																v411 = any(&v410);
																if v411 {
																	{ let mut b = bits(&v410); if b != 0 { let a = l64(add64(v407, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v295, v296) = (v393, v394);
																	break 'b60;
																} else {
																	(v295, v296) = (v393, v394);
																	break 'b60;
																}
															} else {
																(v295, v296) = (v393, v394);
																break 'b60;
															}
														} else {
															(v295, v296) = (v177, v178);
															break 'b60;
														}
													} else {
														(v295, v296) = (v177, v178);
														break 'b60;
													}
												} else {
													(v295, v296) = (v177, v178);
													break 'b60;
												}
											}
											v297 = bic_r(v190, v295);
											(v176, v177, v178) = (v297, v295, v296);
											continue 'l18;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v181 = bic_r(v52, v177);
								v182 = any(&v181);
								if v182 {
									v418 = add64(a0, splat64(316u64 as u64));
									v419 = lda_u32(v418, v181);
									v421 = ceq_r(v419, splat(4294967295u32 as u32));
									v422 = and_r(v181, v421);
									v423 = bsl_r(v422, splat(4294967295u32 as u32), v178);
									v424 = orr_r(v177, v422);
									v425 = bic_r(v181, v424);
									v426 = any(&v425);
									if v426 {
										v429 = lda_u32(v418, v425);
										if92aa0906f099749(cx, fp.wrapping_add(1536), v425[0], v425[1], a0[0], a0[1], a0[2], a0[3], v429[0], v429[1]);
										(v171, v172) = (v424, v423);
										break 'b19;
									} else {
										(v171, v172) = (v424, v423);
										break 'b19;
									}
								} else {
									(v171, v172) = (v177, v178);
									break 'b19;
								}
							}
						} else {
							(v171, v172) = (v48, v49);
							break 'b19;
						}
					}
					v173 = bic_r(v43, v171);
					v174 = any(&v173);
					if v174 {
						(v43, v44, v45) = (v173, v171, v172);
						continue 'l3;
					} else {
						v41 = v172;
						break 'b4;
					}
				}
			}
		} else {
			v39 = ief16e5ea74332787(cx, fp.wrapping_add(0), v2[0], v2[1], v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `src_item`, called.
pub(super) unsafe extern "C" fn if30a263cdd4ed1d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u64, a4: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v48: bool;
	let mut v55: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v63: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v88: u32;
	v2 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v18 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v21 = (fp as u64).wrapping_add(7680);
	v22 = (fp as u64).wrapping_add(27648);
	v23 = v21.wrapping_sub(v22);
	idf112c784c19d048(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v18, v23);
	v25 = v21.wrapping_add(16u64);
	v26 = (((v25 as u64)) as *const u64).read_unaligned();
	v27 = v21.wrapping_add(44u64);
	v28 = (((v27 as u64)) as *const u32).read_unaligned();
	v29 = v21.wrapping_add(48u64);
	v30 = (((v29 as u64)) as *const u32).read_unaligned();
	v31 = v21.wrapping_add(52u64);
	v32 = (((v31 as u64)) as *const u32).read_unaligned();
	(v34, v35, v36, v37, v38, v39, v40) = (v30, v28, a1, 0u32, v26, v14, v32);
	'l1: loop {
		'b9: {
			'b4: {
				v41 = v34.wrapping_sub(v35);
				v42 = i163d3be5934b6f52(cx, fp.wrapping_add(18944), v2[0], v2[1], v21);
				v43 = v41.wrapping_add(v42);
				if ((v36 < v43)) {
					break 'b4;
				} else {
					if ((v37.wrapping_add(1u32) == v20)) {
						break 'b4;
					} else {
						v55 = v36.wrapping_sub(v43);
						idf112c784c19d048(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v40, v23);
						v57 = (((v25 as u64)) as *const u64).read_unaligned();
						v58 = (((v27 as u64)) as *const u32).read_unaligned();
						v59 = (((v29 as u64)) as *const u32).read_unaligned();
						v60 = (((v31 as u64)) as *const u32).read_unaligned();
						(v79, v80, v81, v82, v83, v84) = (v39, v59, v58, v55, v57, v60);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v36 >= v41)) as u8));
				v48 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v48 {
					v63 = (((v38.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v66 = id1be3d092f62a3b3(cx, fp.wrapping_add(20480), v2[0], v2[1], v38, 0u32, v63.wrapping_add(v36).wrapping_sub(v41), 1u32, 0u64);
					v68 = (((v66 as i64)) as u32);
					v72 = v68;
					break 'b10;
				} else {
					v70 = v35.wrapping_add(v36);
					v72 = v70;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v72);
			v74 = (fp as u64).wrapping_add(16384);
			v75 = a4.wrapping_add(v74);
			core::ptr::copy((v21 as u64) as *const u8, (v75 as u64) as *mut u8, 80);
			v77 = orr_r(v39, v2);
			(v79, v80, v81, v82, v83, v84) = (v77, v34, v35, v36, v38, v40);
			break 'b9;
		}
		v85 = bic_r(v2, v79);
		v86 = any(&v85);
		if v86 {
			v88 = v37.wrapping_add(1u32);
			if v86 {
				(v34, v35, v36, v37, v38, v39, v40) = (v80, v81, v82, v88, v83, v79, v84);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_place_items`'s chunk of every lane.
pub(super) unsafe fn if32d3e8548be4be6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib4cd6a0555e72473(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

