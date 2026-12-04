//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rr_view`, called.
pub(super) unsafe fn ic213378481978cd5(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v24: R<2>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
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
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v29;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `sk_decode_in`, called.
pub(super) unsafe fn ic2316a6cfaf696f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<2> {
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v24: i64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v75: u32;
	let mut v83: u32;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v96: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v135: bool;
	let mut v142: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v198: u64;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v151: u64;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v169: u64;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v216: R<2>;
	let mut v212: bool;
	let mut v177: R<2>;
	let mut v224: bool;
	let mut v217: u64;
	let mut v218: u64;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v252: bool;
	let mut v315: R<4>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v234: u64;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v226: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v328: bool;
	let mut v321: bool;
	let mut v244: R<2>;
	let mut v265: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v281: R<4>;
	let mut v282: u64;
	let mut v285: R<4>;
	let mut v288: u64;
	let mut v291: R<4>;
	let mut v292: u64;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v361: R<4>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v420: u64;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v299: R<4>;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v423: u32;
	let mut v446: bool;
	let mut v383: bool;
	let mut v425: u64;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v433: u32;
	let mut v459: R<4>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v394: i64;
	let mut v395: u64;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v475: u64;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v402: R<4>;
	let mut v486: R<4>;
	'b5: {
		v11 = k;
		v18 = false;
		v24 = 0i64;
		v39 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v11, 24);
		{ let i = words2(iota(0)); stj_u64(v11, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words2(iota(0)); stj_u32(v11, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v44 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words2(iota(0)); stj_u32(v11, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words2(iota(0)); stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v48 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
		v51 = cne_r(v48, splat(1u32 as u32));
		v52 = and_r(v11, v51);
		v53 = bic_r(v11, v52);
		v54 = any(&v53);
		if v54 {
			'b7: {
				v56 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
				v57 = v56;
				i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, a0);
				v59 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v59)[last(&v53)] as u64));
				if v54 {
					v65 = 0u32;
					'l6: loop {
						v66 = a0.wrapping_add(80u64);
						v68 = v66.wrapping_add(((v65 as u64)));
						v69 = i0ddc3080b22ea4b3(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
						(((v68 as u64)) as *mut u8).write_unaligned((words2(v69)[last(&v53)] as u8));
						if v54 {
							v75 = v65.wrapping_add(1u32);
							if v54 {
								if ((v75 < 256u32)) {
									v65 = v75;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v54 {
					(v83, v84) = (0u32, splat64(v24 as u64));
					'l14: loop {
						v85 = a0.wrapping_add(336u64);
						v88 = v85.wrapping_add((((v83 as u64)).wrapping_mul(4u64)));
						v89 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
						v91 = shr64(v89, (1u64 as u32) % 64);
						v96 = bsl_w(v53, eor_r(v91, sub64(R([vdupq_n_u32(0); 4]), and_r(v89, splat64(1u64 as u64)))), v84);
						(((v88 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(v96)))[last(&v53)] as i32));
						if v54 {
							v111 = v83.wrapping_add(1u32);
							if v54 {
								if ((v111 < 256u32)) {
									(v83, v84) = (v111, v96);
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v100 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
			v101 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v103 = ceq_r(v101, R([vdupq_n_u32(0); 2]));
			v104 = and_r(v53, v103);
			v105 = orr_r(v52, v104);
			v106 = bic_r(v53, v105);
			v107 = any(&v106);
			if v107 {
				'b30: {
					v120 = ceq_r(v57, splat(0u32 as u32));
					v121 = and_r(v106, v120);
					v122 = bic_r(v106, v120);
					v123 = any(&v121);
					if v123 {
						v127 = lt64(splat64(64u64 as u64), v100);
						v128 = and_r(v121, v127);
						v129 = orr_r(v105, v128);
						v130 = bic_r(v121, v129);
						v131 = any(&v130);
						if v131 {
							(v139, v140, v141) = (v130, splat(0u32 as u32), splat64(v24 as u64));
							'l31: loop {
								v142 = any(&v139);
								if v142 {
									v146 = lt64(cat_w(v140, R([vdupq_n_u32(0); 2])), v100);
									v147 = and_r(v139, v146);
									v148 = any(&v147);
									if v148 {
										v151 = a0.wrapping_add(1360u64);
										v154 = add64(splat64(v151 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
										v155 = add64(v154, splat64(0u64 as u64));
										v156 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, v39);
										v158 = shr64(v156, (1u64 as u32) % 64);
										v163 = bsl_w(v147, eor_r(v158, sub64(R([vdupq_n_u32(0); 4]), and_r(v156, splat64(1u64 as u64)))), v141);
										{ let i = words2(v140); stj_u64(v147, v163, |j| ((0u64.wrapping_add((v151 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v165 = add64(v154, splat64(8u64 as u64));
										v166 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, v39);
										{ let i = words2(v140); stj_u64(v147, v166, |j| ((0u64.wrapping_add((v151 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v169 = a0.wrapping_add(16u64);
										v170 = add_r(v140, splat(1u32 as u32));
										(((v169 as u64)) as *mut u64).write_unaligned((l64(cat_w(v170, R([vdupq_n_u32(0); 2])))[last(&v147)] as u64));
										v173 = bic_r(v147, v129);
										v174 = any(&v173);
										if v174 {
											v177 = bsl_r(v173, v170, v140);
											(v139, v140, v141) = (v173, v177, v163);
											continue 'l31;
										} else {
											v134 = v129;
											break 'b30;
										}
									} else {
										v134 = v129;
										break 'b30;
									}
								} else {
									v134 = v129;
									break 'b30;
								}
							}
						} else {
							v134 = v129;
							break 'b30;
						}
					} else {
						v134 = v105;
						break 'b30;
					}
				}
				'b38: {
					v135 = any(&v122);
					if v135 {
						'b43: {
							v181 = ceq_r(v57, splat(1u32 as u32));
							v182 = and_r(v122, v181);
							v183 = bic_r(v122, v181);
							v184 = any(&v182);
							if v184 {
								'b47: {
									v198 = a0.wrapping_add(24u64);
									v199 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v182, v39);
									v201 = shr64(v199, (1u64 as u32) % 64);
									(((v198 as u64)) as *mut i64).write_unaligned((l64(eor_r(v201, sub64(R([vdupq_n_u32(0); 4]), and_r(v199, splat64(1u64 as u64)))))[last(&v182)] as i64));
									if ((!a4)) {
										(v222, v223) = (v182, splat(0u32 as u32));
										'l46: loop {
											'b57: {
												v224 = any(&v222);
												if v224 {
													v229 = clt_r(v223, splat(4096u32 as u32));
													v230 = and_r(v222, v229);
													v231 = any(&v230);
													if v231 {
														v234 = a0.wrapping_add(2384u64);
														{ let i = words2(v223); stj_u32(v230, splat(0u32 as u32), |j| ((0u64.wrapping_add((v234 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v239 = bic_r(v230, v134);
														v240 = any(&v239);
														if v240 {
															v244 = bsl_r(v239, add_r(v223, splat(1u32 as u32)), v223);
															(v222, v223) = (v239, v244);
															continue 'l46;
														} else {
															break 'b57;
														}
													} else {
														break 'b57;
													}
												} else {
													break 'b57;
												}
											}
											v226 = bic_r(v182, v134);
											v216 = v226;
											break 'b47;
										}
									} else {
										v216 = v182;
										break 'b47;
									}
								}
								v217 = a0.wrapping_add(32u64);
								v218 = a0.wrapping_add(40u64);
								if any(&v216) { (((v218 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v216) { (((v217 as u64)) as *mut u64).write_unaligned(0u64); }
								(v247, v248, v249, v250, v251) = (v216, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v134);
								'l52: loop {
									'b66: {
										v252 = any(&v247);
										if v252 {
											v260 = lt64(v248, v100);
											v261 = and_r(v247, v260);
											v262 = any(&v261);
											if v262 {
												'b80: {
													v265 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v261, v39);
													v267 = bsl_w(v261, add64(v249, v265), v249);
													v268 = lt64(splat64(0u64 as u64), v248);
													v270 = and_r(v268, eq64(v265, splat64(0u64 as u64)));
													v273 = orr_r(v270, ge64(v267, splat64(4096u64 as u64)));
													v274 = and_r(v261, v273);
													v275 = bsl_r(v274, splat(if false { u32::MAX } else { 0 }), v250);
													v276 = orr_r(v251, v274);
													v277 = bic_r(v261, v276);
													v278 = any(&v277);
													if v278 {
														v281 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v277, v39);
														v282 = a0.wrapping_add(2384u64);
														v285 = add64(splat64(v282 as u64), mul64(v267, splat64(4u64 as u64)));
														sta_u32(v285, v277, (lo::<2, 4>(v281)));
														v288 = (((v217 as u64)) as *const u64).read_unaligned();
														(((v217 as u64)) as *mut u64).write_unaligned(v288.wrapping_add(1u64));
														v291 = mul64(v281, v281);
														v292 = (((v218 as u64)) as *const u64).read_unaligned();
														(((v218 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v292 as u64), v291))[last(&v277)] as u64));
														break 'b80;
													} else {
														break 'b80;
													}
												}
												if v278 {
													v299 = bsl_w(v277, add64(v248, splat64(1u64 as u64)), v248);
													(v247, v248, v249, v250, v251) = (v277, v299, v267, v275, v276);
													continue 'l52;
												} else {
													(v254, v255) = (v276, v275);
													break 'b66;
												}
											} else {
												(v254, v255) = (v251, v250);
												break 'b66;
											}
										} else {
											(v254, v255) = (v251, v250);
											break 'b66;
										}
									}
									v256 = bic_r(v216, v254);
									v257 = any(&v256);
									if v257 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v210, v211) = (v255, v254);
										break 'b43;
									} else {
										(v210, v211) = (v255, v254);
										break 'b43;
									}
								}
							} else {
								(v210, v211) = (splat(if false { u32::MAX } else { 0 }), v134);
								break 'b43;
							}
						}
						v212 = any(&v183);
						if v212 {
							'b61: {
								v309 = ceq_r(v57, splat(2u32 as u32));
								v310 = and_r(v183, v309);
								v311 = bic_r(v183, v309);
								v312 = any(&v310);
								if v312 {
									v315 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v310, 24);
									(v323, v324, v325, v326, v327) = (v310, splat64(0u64 as u64), splat(if v18 { u32::MAX } else { 0 }), v210, v211);
									'l60: loop {
										'b77: {
											v328 = any(&v323);
											if v328 {
												v336 = lt64(v324, v100);
												v337 = and_r(v323, v336);
												v338 = any(&v337);
												if v338 {
													v341 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, v39);
													v342 = v341;
													v343 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, v39);
													v345 = v342;
													v346 = ge64s(v345, splat64((0i64 as i64) as u64));
													v350 = bsl_r(v337, and_r(v346, lt64(v345, splat64(4294967296u64 as u64))), v325);
													v352 = ceq_r(v350, R([vdupq_n_u32(0); 2]));
													v353 = and_r(v337, v352);
													v354 = bsl_r(v353, splat(if false { u32::MAX } else { 0 }), v326);
													v355 = orr_r(v327, v353);
													v356 = bic_r(v337, v355);
													v357 = any(&v356);
													if v357 {
														v361 = bsl_w(v356, add64(v324, splat64(1u64 as u64)), v324);
														(v323, v324, v325, v326, v327) = (v356, v361, v350, v354, v355);
														continue 'l60;
													} else {
														(v330, v331) = (v355, v354);
														break 'b77;
													}
												} else {
													(v330, v331) = (v327, v326);
													break 'b77;
												}
											} else {
												(v330, v331) = (v327, v326);
												break 'b77;
											}
										}
										v332 = bic_r(v310, v330);
										v333 = any(&v332);
										if v333 {
											v364 = lt64(splat64(1024u64 as u64), v100);
											v365 = v364;
											v366 = bic_r(v332, v365);
											v367 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v370 = orr_r(v364, ceq_r(v367, R([vdupq_n_u32(0); 2])));
											v371 = and_r(v332, v370);
											v372 = bsl_r(v371, splat(if false { u32::MAX } else { 0 }), v331);
											v373 = orr_r(v330, v371);
											v374 = bic_r(v332, v373);
											v375 = any(&v374);
											if v375 {
												i963fe1ad0335c370(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v374, a0);
												(v381, v382) = (v374, splat64(0u64 as u64));
												'l95: loop {
													v383 = any(&v381);
													if v383 {
														v386 = lt64(v382, v100);
														v387 = and_r(v381, v386);
														v388 = any(&v387);
														if v388 {
															v391 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v387, v315);
															v392 = v391;
															v393 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v387, v315);
															v394 = (l64(v392)[first(&v387)] as i64);
															v395 = (l64(v393)[first(&v387)] as u64);
															ie95776bb3ff20bf2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v387, a0, v394, v395);
															v397 = bic_r(v387, v373);
															v398 = any(&v397);
															if v398 {
																v402 = bsl_w(v397, add64(v382, splat64(1u64 as u64)), v382);
																(v381, v382) = (v397, v402);
																continue 'l95;
															} else {
																(v319, v320) = (v372, v373);
																break 'b61;
															}
														} else {
															(v319, v320) = (v372, v373);
															break 'b61;
														}
													} else {
														(v319, v320) = (v372, v373);
														break 'b61;
													}
												}
											} else {
												(v319, v320) = (v372, v373);
												break 'b61;
											}
										} else {
											(v319, v320) = (v331, v330);
											break 'b61;
										}
									}
								} else {
									(v319, v320) = (v210, v211);
									break 'b61;
								}
							}
							v321 = any(&v311);
							if v321 {
								'b87: {
									v406 = ceq_r(v57, splat(3u32 as u32));
									v407 = and_r(v311, v406);
									v408 = bic_r(v311, v406);
									v409 = any(&v407);
									if v409 {
										'b94: {
											if ((!a4)) {
												v420 = (a0 as u64);
												if v409 {
													v423 = 0u32;
													'l96: loop {
														v425 = ((v420 as u64)).wrapping_add(51536u64);
														(((v425.wrapping_add((((v423 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v409 {
															v433 = v423.wrapping_add(1u32);
															if v409 {
																if ((v433 < 8192u32)) {
																	v423 = v433;
																	continue 'l96;
																} else {
																	(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
																	break 'b94;
																}
															} else {
																(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
																break 'b94;
															}
														} else {
															(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
															break 'b94;
														}
													}
												} else {
													(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
													break 'b94;
												}
											} else {
												(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
												break 'b94;
											}
										}
										'l94: loop {
											'b105: {
												v446 = any(&v441);
												if v446 {
													v454 = lt64(v442, v100);
													v455 = and_r(v441, v454);
													v456 = any(&v455);
													if v456 {
														'b118: {
															v459 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v455, v39);
															v461 = bsl_w(v455, add64(v443, v459), v443);
															v462 = lt64(splat64(0u64 as u64), v442);
															v464 = and_r(v462, eq64(v459, splat64(0u64 as u64)));
															v467 = orr_r(v464, ge64(v461, splat64(8192u64 as u64)));
															v468 = and_r(v455, v467);
															v469 = bsl_r(v468, splat(if false { u32::MAX } else { 0 }), v444);
															v470 = orr_r(v445, v468);
															v471 = bic_r(v455, v470);
															v472 = any(&v471);
															if v472 {
																v475 = a0.wrapping_add(51536u64);
																v478 = add64(splat64(v475 as u64), mul64(v461, splat64(4u64 as u64)));
																v479 = i273ae483f28b1f31(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v471, v39);
																sta_u32(v478, v471, (lo::<2, 4>(v479)));
																break 'b118;
															} else {
																break 'b118;
															}
														}
														if v472 {
															v486 = bsl_w(v471, add64(v442, splat64(1u64 as u64)), v442);
															(v441, v442, v443, v444, v445) = (v471, v486, v461, v469, v470);
															continue 'l94;
														} else {
															(v448, v449) = (v470, v469);
															break 'b105;
														}
													} else {
														(v448, v449) = (v445, v444);
														break 'b105;
													}
												} else {
													(v448, v449) = (v445, v444);
													break 'b105;
												}
											}
											v450 = bic_r(v407, v448);
											v451 = any(&v450);
											if v451 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v415, v416) = (v449, v448);
												break 'b87;
											} else {
												(v415, v416) = (v449, v448);
												break 'b87;
											}
										}
									} else {
										(v415, v416) = (v319, v320);
										break 'b87;
									}
								}
								v417 = bsl_r(v408, splat(if false { u32::MAX } else { 0 }), v415);
								v418 = orr_r(v416, v408);
								(v187, v188) = (v418, v417);
								break 'b38;
							} else {
								(v187, v188) = (v320, v319);
								break 'b38;
							}
						} else {
							(v187, v188) = (v211, v210);
							break 'b38;
						}
					} else {
						(v187, v188) = (v134, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v189 = bic_r(v106, v187);
				v190 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
				v191 = v190;
				v192 = and_r(v189, v191);
				v193 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v196 = bsl_r(v189, and_r(v190, ceq_r(v193, splat(a3 as u32))), v188);
				v63 = v196;
				break 'b5;
			} else {
				v63 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v63 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v63;
}

/// `po_entry`, called.
pub(super) unsafe fn ic236b020cb154de4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v65: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v1)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a4)[first(&v1)] as u64);
		v32 = eq64(a4, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			v37 = ic8377e1ad8a22b8e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			sta_u32(a3, v1, splat(4294967295u32 as u32));
			sta_u32(a4, v1, splat(4294967295u32 as u32));
			v40 = lda_u64(a1, v1);
			v41 = i6454ca7b54734f3e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2);
			v42 = i71158c144c92c19e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, v40, v37, v41);
			v44 = cne_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v45);
			v47 = any(&v46);
			if v47 {
				v53 = lo::<2, 4>(v37);
				v54 = add64(a1, splat64(8u64 as u64));
				v55 = lda_u64(v54, v46);
				v57 = lda_u32(add64(v55, splat64(320u64 as u64)), v46);
				(v60, v61, v62) = (v46, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v63 = any(&v60);
						if v63 {
							v73 = clt_r(v61, v57);
							v76 = and_r(v73, ceq_r(v62, splat(4294967295u32 as u32)));
							v77 = and_r(v60, v76);
							v78 = any(&v77);
							if v78 {
								v81 = cne_r(v53, splat(0u32 as u32));
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = lda_u64(v54, v83);
								v91 = lda_u32(add64(v84, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v61), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83);
								v94 = and_r(v81, ceq_r(v91, v53));
								v95 = and_r(v77, v94);
								v96 = bsl_r(v95, v61, v62);
								v97 = bic_r(v77, v45);
								v98 = any(&v97);
								if v98 {
									v102 = bsl_r(v97, add_r(v61, splat(1u32 as u32)), v61);
									(v60, v61, v62) = (v97, v102, v96);
									continue 'l6;
								} else {
									v65 = v96;
									break 'b11;
								}
							} else {
								v65 = v62;
								break 'b11;
							}
						} else {
							v65 = v62;
							break 'b11;
						}
					}
					v67 = ceq_r(v65, splat(4294967295u32 as u32));
					v68 = and_r(v46, v67);
					v69 = orr_r(v45, v68);
					v70 = bic_r(v46, v69);
					v71 = any(&v70);
					if v71 {
						v105 = lda_u64(v54, v70);
						v106 = mul_r(splat(8u32 as u32), v65);
						v112 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
						sta_u32(a4, v70, v112);
						v114 = lda_u64(v54, v70);
						v120 = lda_u32(add64(v114, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v106, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
						sta_u32(a3, v70, v120);
						v122 = bsl_r(v70, v65, splat(4294967295u32 as u32));
						v51 = v122;
						break 'b5;
					} else {
						v51 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v51 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v49 = i68e027d98223bac6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, v25, v30);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `ukl_stc_u32`, called.
pub(super) unsafe fn ic25a25f3f5cba659(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v28: R<4>;
	let mut v33: bool;
	v2 = k;
	v8 = (l64(a0)[first(&v2)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v2, v10);
	v12 = any(&v11);
	if v12 {
		'b5: {
			v20 = ceq_r(and_r((lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
			v21 = and_r(v2, v20);
			v22 = bic_r(v2, v20);
			v23 = any(&v21);
			if v23 {
				v28 = add64(a0, a1);
				sta_u32(v28, v21, (lo::<2, 4>(a2)));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v33 = any(&v22);
		if v33 {
			i36ce96488765b98f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0, a1, a2, 32u32);
			return ;
		} else {
			return ;
		}
	} else {
		i7ac77141bffd6e73(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1, a2);
		return ;
	}
}

/// `phase_ixopen`, called.
pub(super) unsafe fn ic27bcbea8b5c7bb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v94: R<2>;
	let mut v97: u64;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v182: u16;
	let mut v183: u32;
	let mut v184: u64;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v264: R<2>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: u32;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v26 = (cx.fp as u64 + 256);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v26 as u64) as *mut u8, 480); }
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = (((v26 as u64)) as *const u32).read_unaligned();
			v39 = clt_r(v30, splat(v37 as u32));
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v40, splat64(a0 as u64), splat64(v26 as u64), v30);
				v45 = v26.wrapping_add(16u64);
				v46 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v40, v30), 4);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words2(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 2])));
								v80 = v26.wrapping_add(56u64);
								v82 = add64(splat64(v80 as u64), mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = (cx.fp as u64 + 260);
						v62 = (((base_on(&v60, (v61 as u64)) as u64)) as *const u32).read_unaligned();
						v64 = cge_r(v30, splat(v62 as u32));
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v97 = v26.wrapping_add(36u64);
								v99 = ld_u32((0u64.wrapping_add((v97 as u64))) as *const u8, ix_on(v65, v30), 4);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = (cx.fp as u64 + 476);
									v117 = (((v116 as u64)) as *const u32).read_unaligned();
									v121 = bsl_r(v103, splat(v117.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0) as u32), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = (cx.fp as u64 + 476);
							v132 = (((base_on(&v129, (v131 as u64)) as u64)) as *const u32).read_unaligned();
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, splat(v132 as u32), v33));
							v135 = (((v131 as u64)) as *const u32).read_unaligned();
							v137 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v65, a2, 1u32, splat(4u32.wrapping_mul(v135) as u32), splat(8u32 as u32));
							v139 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), 8u32);
							v140 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v65, a2, 1u32, v134, 8u32);
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words2(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v149, a0, v156, v137, splat(v157 as u32), 4u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = (cx.fp as u64 + 472);
								v169 = (((base_on(&v167, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v173 = (((base_on(&v167, (a0.wrapping_add(((v169.wrapping_add(32u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v175 = and_r(v165, splat(if ((v173 == 1u32)) { u32::MAX } else { 0 }));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = (((base_on(&v177, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v182 = (((base_on(&v177, (a0.wrapping_add(((v178 as u64))).wrapping_add(16u64) as u64)) as u64)) as *const u16).read_unaligned();
								v183 = (v182 as u32);
								v184 = v26.wrapping_add(56u64);
								v188 = ld_u32(base_on(&v177, 0u64.wrapping_add((v184 as u64)).wrapping_add(0u64)), ix_on(v177, v30), 32);
								v191 = and_r(v175, ceq_r(splat(v183 as u32), v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words2(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								'b34: {
									v213 = (cx.fp as u64 + 484);
									v214 = (((v213 as u64)) as *const u32).read_unaligned();
									v217 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, splat(4u32.wrapping_mul(v214.wrapping_add(1u32)) as u32), splat(8u32 as u32));
									v218 = (cx.fp as u64 + 476);
									v219 = (((v218 as u64)) as *const u32).read_unaligned();
									if ((v219 > 1u32)) {
										v223 = (((v218 as u64)) as *const u32).read_unaligned();
										v224 = bsl_r(v210, splat(v223 as u32), v34);
										v228 = v224;
										break 'b34;
									} else {
										v226 = bsl_r(v210, splat(1u32 as u32), v34);
										v228 = v226;
										break 'b34;
									}
								}
								v230 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v228), 8u32);
								v231 = ceq_r(v217, splat(4294967295u32 as u32));
								v234 = orr_r(v231, ceq_r(v230, splat(4294967295u32 as u32)));
								v235 = and_r(v210, v234);
								v236 = orr_r(v109, v235);
								v237 = bic_r(v210, v208);
								v238 = bic_r(v237, v236);
								v239 = any(&v238);
								if v239 {
									v241 = add_r(v44, splat(24u32 as u32));
									v243 = add64(splat64(a0 as u64), cat_w(v241, R([vdupq_n_u32(0); 2])));
									v244 = (((v213 as u64)) as *const u32).read_unaligned();
									{ let i = words2(v241); stj_u64(v238, splat64(((v244.wrapping_sub(1u32) as u64)) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v248 = add_r(v44, splat(32u32 as u32));
									v249 = (((v213 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v238, a0, v248, v217, splat(v249.wrapping_add(1u32) as u32), 4u32);
									v252 = add_r(v44, splat(40u32 as u32));
									v253 = (((v218 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v238, a0, v252, v230, splat(v253 as u32), 4u32);
									v255 = add_r(v44, splat(48u32 as u32));
									v256 = (((v218 as u64)) as *const u32).read_unaligned();
									v258 = add_r(v230, splat(4u32.wrapping_mul(v256) as u32));
									v259 = (((v218 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v238, a0, v255, v258, splat(v259 as u32), 4u32);
									(v196, v197) = (v236, v228);
									break 'b26;
								} else {
									(v196, v197) = (v236, v228);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v264 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v264, v196, v110, v111, v197);
						continue 'l1;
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
}

/// `po_group_walk`, called.
pub(super) unsafe fn ic2b053f12617868e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v28: R<4>;
	let mut v31: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v252: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v227: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v119: R<2>;
	let mut v134: R<4>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	'b5: {
		v4 = k;
		v10 = 0u32;
		v13 = 0u64;
		v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = if9316a91147efd6b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = i9fa8273891bf32ec(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v21 = v20;
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b8: {
				v28 = orr_r(splat64(a3 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
				if v24 {
					if ((0u32 < v18)) {
						(v33, v34, v35, v36, v37, v38) = (0u32, splat(v10 as u32), a4, splat64(0u64 as u64), splat64(v13 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v39 = fla(cx.fp as u64 + 11264, 4);
								{ let i = words2(iota(0)); stj_u32(v23, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v41 = fla(cx.fp as u64 + 11520, 4);
								{ let i = words2(iota(0)); stj_u32(v23, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v43 = fla(cx.fp as u64 + 11776, 4);
								{ let i = words2(iota(0)); stj_u32(v23, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v45 = ceq_r(splat(v33 as u32), a2);
								v50 = orr_r(v45, splat(if ((((a3.wrapping_shr(((v33 as u64)) as u32) & 1u64)) != 0u64)) { u32::MAX } else { 0 }));
								v51 = v50;
								v52 = bic_r(v23, v51);
								v53 = any(&v52);
								if v53 {
									v64 = i9ea8882faae6578b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v52, a0, a1, v33);
									v66 = bsl_r(v52, ceq_r(v64, R([vdupq_n_u32(0); 2])), v50);
									v69 = v66;
									break 'b16;
								} else {
									v69 = v50;
									break 'b16;
								}
							}
							'b20: {
								v70 = v69;
								v71 = bic_r(v23, v70);
								v72 = any(&v71);
								if v72 {
									v74 = ic93cffff247d4897(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v71, a0, a1, v33);
									v75 = bsl_r(v71, v74, v69);
									v78 = v75;
									break 'b20;
								} else {
									v78 = v69;
									break 'b20;
								}
							}
							'b23: {
								v79 = v78;
								v80 = bic_r(v23, v79);
								v81 = any(&v80);
								if v81 {
									v83 = ic236b020cb154de4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v80, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), v39, v41);
									v85 = bsl_r(v80, ceq_r(v83, splat(4294967295u32 as u32)), v78);
									v88 = v85;
									break 'b23;
								} else {
									v88 = v78;
									break 'b23;
								}
							}
							'b28: {
								v89 = v88;
								v90 = and_r(v23, v89);
								v91 = bic_r(v23, v90);
								v92 = bic_r(v91, v22);
								v93 = any(&v92);
								if v93 {
									v95 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v92, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), v28, v43);
									v96 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(4 * r))));
									v98 = ceq_r(v96, splat(0u32 as u32));
									v99 = and_r(v92, v98);
									v100 = orr_r(v90, v99);
									v101 = bic_r(v92, v100);
									v102 = bic_r(v101, v22);
									v103 = any(&v102);
									if v103 {
										(v114, v115, v116) = (v102, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v117 = any(&v114);
												if v117 {
													v129 = clt_r(v115, v19);
													v130 = and_r(v114, v129);
													v131 = any(&v130);
													if v131 {
														'b45: {
															v134 = fla(cx.fp as u64 + 12544, 8);
															{ let i = words2(iota(0)); stj_u64(v130, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v136 = (words2(v115)[first(&v130)] as u32);
															v137 = ib245c340deb12909(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v130, splat64(a0 as u64), splat64(a1 as u64), a2, v136, v134);
															v138 = ceq_r(v137, splat(1u32 as u32));
															v139 = v138;
															v140 = and_r(v130, v139);
															v141 = any(&v140);
															if v141 {
																v144 = ld64n((cx.fp as u64 + 12544) as u64);
																v145 = i9c0e891a44823293(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v140, a0, a1, v144, a3);
																v147 = bsl_r(v140, ceq_r(v145, R([vdupq_n_u32(0); 2])), v138);
																v150 = v147;
																break 'b45;
															} else {
																v150 = v138;
																break 'b45;
															}
														}
														'b52: {
															v151 = v150;
															v152 = and_r(v130, v151);
															v153 = any(&v152);
															if v153 {
																v155 = ld64n((cx.fp as u64 + 12544) as u64);
																v156 = iec33181c4f73e9f4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v152, a0, a1, v33, v155);
																v158 = bsl_r(v152, ceq_r(v156, R([vdupq_n_u32(0); 2])), v150);
																v161 = v158;
																break 'b52;
															} else {
																v161 = v150;
																break 'b52;
															}
														}
														v162 = v161;
														v163 = and_r(v130, v162);
														v164 = bsl_r(v163, splat(1u32 as u32), v116);
														v165 = bic_r(v130, v22);
														v166 = any(&v165);
														if v166 {
															v169 = bsl_r(v165, add_r(v115, splat(1u32 as u32)), v115);
															(v114, v115, v116) = (v165, v169, v164);
															continue 'l29;
														} else {
															v119 = v164;
															break 'b38;
														}
													} else {
														v119 = v116;
														break 'b38;
													}
												} else {
													v119 = v116;
													break 'b38;
												}
											}
											v121 = cne_r(v119, splat(0u32 as u32));
											v122 = and_r(v102, v121);
											v123 = orr_r(v100, v122);
											v124 = bic_r(v102, v123);
											v125 = bic_r(v124, v22);
											v126 = any(&v125);
											if v126 {
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(4 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v125, v174);
												v176 = bic_r(v125, v174);
												v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(4 * r))));
												v178 = bsl_r(v175, v177, v34);
												v179 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(4 * r))));
												v180 = bsl_r(v176, v179, v178);
												v182 = ceq_r(v180, splat(4294967295u32 as u32));
												v183 = and_r(v125, v182);
												v184 = orr_r(v123, v183);
												v185 = bic_r(v125, v184);
												v186 = bic_r(v185, v22);
												v187 = any(&v186);
												if v187 {
													v190 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v186, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), splat64(a3 as u64), v43);
													v192 = ceq_r(v190, splat(0u32 as u32));
													v193 = and_r(v186, v192);
													v194 = orr_r(v184, v193);
													v195 = bic_r(v186, v194);
													v196 = bic_r(v195, v22);
													v197 = any(&v196);
													if v197 {
														v200 = fla(cx.fp as u64 + 12800, 4);
														{ let i = words2(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v202 = fla(cx.fp as u64 + 13056, 4);
														{ let i = words2(iota(0)); stj_u32(v196, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v204 = fla(cx.fp as u64 + 13312, 8);
														{ let i = words2(iota(0)); stj_u64(v196, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v206 = i53c22594e65f61b5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, a0, a1, v33);
														v207 = ie81703f72edf1df0(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, v206, v190, v200);
														v208 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(4 * r))));
														v209 = i4e7116a7865c4945(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, splat64(a0 as u64), v180, v207, v208, v204);
														v210 = i41b011789a615440(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, a0, v180, 0u64, 0u32);
														v211 = i644b7abbfad679fa(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v196, splat64(a0 as u64), splat64(a1 as u64), splat(v33 as u32), v180, v190, v210, v202);
														v213 = lt64(v211, v35);
														v214 = and_r(v196, v213);
														v215 = bsl_w(v214, v211, v35);
														v216 = add64(v36, v209);
														v218 = lt64(v216, v36);
														v219 = and_r(v196, v218);
														v220 = bic_r(v196, v218);
														v222 = bsl_w(v220, v216, bsl_w(v219, splat64(18446744073709551615u64 as u64), v37));
														v223 = bsl_w(v196, v222, v36);
														v224 = bsl_r(v196, splat(1u32 as u32), v38);
														(v106, v107, v108, v109, v110) = (v180, v215, v223, v222, v224);
														break 'b28;
													} else {
														(v106, v107, v108, v109, v110) = (v180, v35, v36, v37, v38);
														break 'b28;
													}
												} else {
													(v106, v107, v108, v109, v110) = (v180, v35, v36, v37, v38);
													break 'b28;
												}
											} else {
												(v106, v107, v108, v109, v110) = (v34, v35, v36, v37, v38);
												break 'b28;
											}
										}
									} else {
										(v106, v107, v108, v109, v110) = (v34, v35, v36, v37, v38);
										break 'b28;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v34, v35, v36, v37, v38);
									break 'b28;
								}
							}
							if v24 {
								v227 = v33.wrapping_add(1u32);
								if v24 {
									if ((v227 < v18)) {
										(v33, v34, v35, v36, v37, v38) = (v227, v106, v107, v108, v109, v110);
										continue 'l9;
									} else {
										(v55, v56, v57) = (v110, v107, v108);
										break 'b8;
									}
								} else {
									(v55, v56, v57) = (v110, v107, v108);
									break 'b8;
								}
							} else {
								(v55, v56, v57) = (v110, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v55, v56, v57) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v55, v56, v57) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v24 {
				'b17: {
					v236 = cne_r(v55, splat(0u32 as u32));
					v237 = and_r(v23, v236);
					v238 = bic_r(v23, v236);
					v239 = any(&v237);
					if v239 {
						v242 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v237, v57, 65536u64);
						v243 = add64(v56, v242);
						v245 = lt64(v243, v56);
						v246 = bic_r(v237, v245);
						v247 = bsl_w(v246, v243, splat64(18446744073709551615u64 as u64));
						v250 = v247;
						break 'b17;
					} else {
						v250 = splat64(v13 as u64);
						break 'b17;
					}
				}
				v252 = bsl_w(v23, bsl_w(v238, splat64(18446744073709551615u64 as u64), v250), splat64(18446744073709551615u64 as u64));
				v31 = v252;
				break 'b5;
			} else {
				v31 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v31 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v31;
}

/// `po_close`, called.
pub(super) unsafe fn ic2bbb476af566628(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v213: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v210: R<2>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v17 = 0u64;
		v18 = (l64(a0)[first(&v4)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a2)[first(&v4)] as u64);
		v29 = eq64(a2, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a3)[first(&v4)] as u64);
		v34 = eq64(a3, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a4)[first(&v4)] as u64);
		v39 = eq64(a4, splat64(v37 as u64));
		v40 = bic_r(v4, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			(v49, v50, v51, v52, v53, v54) = (v4, v10, splat(if v16 { u32::MAX } else { 0 }), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64));
			'l3: loop {
				(v56, v57, v58, v59, v60, v61, v62, v63) = (v49, splat(0u32 as u32), v50, v51, v52, v53, v54, splat(if false { u32::MAX } else { 0 }));
				'l5: loop {
					'b10: {
						v64 = any(&v56);
						if v64 {
							v82 = lda_u32(add64(a1, splat64(52u64 as u64)), v56);
							v84 = clt_r(v57, v82);
							v85 = and_r(v56, v84);
							v86 = any(&v85);
							if v86 {
								'b17: {
									v89 = lda_u64(a2, v85);
									v90 = cat_w(v57, R([vdupq_n_u32(0); 2]));
									v94 = ne64(and_r(shrv64(v89, and_r(lo::<2, 4>(v90), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v95 = and_r(v85, v94);
									v96 = bic_r(v85, v95);
									v97 = bic_r(v96, v58);
									v98 = any(&v97);
									if v98 {
										'b18: {
											v101 = lda_u64(a2, v97);
											v102 = fla(cx.fp as u64 + 10240, 4);
											v103 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v97, a0, a1, v57, v101, v102);
											v104 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
											v105 = ceq_r(v104, splat(0u32 as u32));
											v106 = v105;
											v107 = bic_r(v97, v106);
											v108 = any(&v107);
											if v108 {
												v120 = lda_u64(a2, v107);
												v121 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v107, a0, a1, v57, v120);
												v123 = bsl_r(v107, ceq_r(v121, R([vdupq_n_u32(0); 2])), v105);
												v126 = v123;
												break 'b18;
											} else {
												v126 = v105;
												break 'b18;
											}
										}
										v127 = v126;
										v128 = and_r(v97, v127);
										v129 = orr_r(v95, v128);
										v130 = bic_r(v97, v129);
										v131 = bic_r(v130, v58);
										v132 = any(&v131);
										if v132 {
											'b25: {
												v134 = fla(cx.fp as u64 + 10496, 48);
												v135 = lda_u64(a2, v131);
												v136 = fla(cx.fp as u64 + 12032, 48);
												v137 = (l64(a0)[first(&v131)] as u64);
												v139 = eq64(a0, splat64(v137 as u64));
												v140 = bic_r(v131, v139);
												v141 = (l64(a1)[first(&v131)] as u64);
												v143 = eq64(a1, splat64(v141 as u64));
												v144 = bic_r(v131, v143);
												v145 = orr_r(v140, v144);
												v146 = any(&v145);
												if v146 {
													i67e0a7d480db8009(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v131, a0, a1, v57, v135);
													v150 = fla(cx.fp as u64 + 28672, 48);
													cpy(at((cx.fp as u64 + 12032), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v131, 48);
													break 'b25;
												} else {
													iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v131, v137, v141, v57, v135);
													v154 = fla(cx.fp as u64 + 28672, 48);
													cpy(at((cx.fp as u64 + 12032), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v131, 48);
													break 'b25;
												}
											}
											cpy(at((cx.fp as u64 + 10496), iota(0), 48), at((cx.fp as u64 + 12032), iota(0), 48), &v131, 48);
											v158 = fla(cx.fp as u64 + 10540, 48);
											v159 = ld_u32(((cx.fp as u64 + 10540)) as *const u8, iota(0), 48);
											v161 = ceq_r(v159, splat(0u32 as u32));
											v162 = and_r(v131, v161);
											v163 = bsl_r(v162, splat(if false { u32::MAX } else { 0 }), v59);
											v164 = orr_r(v58, v162);
											v165 = bic_r(v131, v129);
											v166 = bic_r(v165, v164);
											v167 = any(&v166);
											if v167 {
												'b30: {
													v169 = lda_u64(a3, v166);
													v170 = lda_u64(a4, v166);
													v171 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v166, v134, v169, v170);
													sta_u64(a3, v166, v171);
													v173 = lda_u64(a4, v166);
													v174 = fla(cx.fp as u64 + 10504, 48);
													v175 = ld_u64(((cx.fp as u64 + 10504)) as *const u8, iota(0), 48);
													v176 = ge64(splat64(4294967295u64 as u64), v173);
													v179 = and_r(v176, ge64(splat64(4294967295u64 as u64), v175));
													v180 = and_r(v166, v179);
													v183 = bsl_w(v180, shr64(mul64(v173, v175), (16u64 as u32) % 64), v60);
													v184 = bic_r(v166, v129);
													v185 = bic_r(v184, v180);
													v186 = any(&v185);
													if v186 {
														v190 = ge64(v173, v175);
														v191 = and_r(v185, v190);
														v192 = bic_r(v185, v190);
														v194 = bsl_w(v192, v175, bsl_w(v191, v173, v61));
														v196 = bsl_w(v192, v173, bsl_w(v191, v175, v62));
														v198 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v185, shr64(v194, (16u64 as u32) % 64), v196);
														v199 = bsl_w(v185, v198, v183);
														(v202, v203, v204) = (v199, v194, v196);
														break 'b30;
													} else {
														(v202, v203, v204) = (v183, v61, v62);
														break 'b30;
													}
												}
												sta_u64(a4, v166, v202);
												v206 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v90), splat(63)));
												v207 = lda_u64(a2, v166);
												sta_u64(a2, v166, orr_r(v207, v206));
												v210 = bsl_r(v166, splat(if true { u32::MAX } else { 0 }), v63);
												(v111, v112, v113, v114, v115, v116) = (v164, v163, v202, v203, v204, v210);
												break 'b17;
											} else {
												(v111, v112, v113, v114, v115, v116) = (v164, v163, v60, v61, v62, v63);
												break 'b17;
											}
										} else {
											(v111, v112, v113, v114, v115, v116) = (v58, v59, v60, v61, v62, v63);
											break 'b17;
										}
									} else {
										(v111, v112, v113, v114, v115, v116) = (v58, v59, v60, v61, v62, v63);
										break 'b17;
									}
								}
								v117 = bic_r(v85, v111);
								v118 = any(&v117);
								if v118 {
									v213 = bsl_r(v117, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57, v58, v59, v60, v61, v62, v63) = (v117, v213, v111, v112, v113, v114, v115, v116);
									continue 'l5;
								} else {
									(v66, v67, v68, v69, v70, v71) = (v111, v116, v112, v113, v114, v115);
									break 'b10;
								}
							} else {
								(v66, v67, v68, v69, v70, v71) = (v58, v63, v59, v60, v61, v62);
								break 'b10;
							}
						} else {
							(v66, v67, v68, v69, v70, v71) = (v58, v63, v59, v60, v61, v62);
							break 'b10;
						}
					}
					v72 = bic_r(v49, v66);
					v74 = ceq_r(v67, R([vdupq_n_u32(0); 2]));
					v75 = and_r(v72, v74);
					v76 = bsl_r(v75, splat(if true { u32::MAX } else { 0 }), v68);
					v77 = orr_r(v66, v75);
					v78 = bic_r(v49, v77);
					v79 = any(&v78);
					if v79 {
						(v49, v50, v51, v52, v53, v54) = (v78, v77, v76, v69, v70, v71);
						continue 'l3;
					} else {
						v47 = v76;
						break 'b4;
					}
				}
			}
		} else {
			v45 = id4d47676b57cc1ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, v22, v27, v32, v37);
			v47 = v45;
			break 'b4;
		}
	}
	return v47;
}

/// `layer_part`, called.
pub(super) unsafe fn ic2bd5be335be9a57(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = id59c7ae05c93466d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, v11, 0u32, v34, 0u32, 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v24, v11, 0u32, v17, 0u32, 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `anti_rows_clear`'s chunk of every lane.
pub(super) unsafe fn ic300739e453daf87(cx: Cx) {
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
	iec7b76eb40fff3d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_stc_window`, called.
pub(super) unsafe fn ic3092915afdacaf5(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `ic_data`, called.
pub(super) unsafe fn ic330d909a49618de(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn ic370168e56395459(cx: Cx) {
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
	icd72904f7f14a8f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kill_less`, called.
pub(super) unsafe fn ic370314e0f440792(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 2]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 2]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 2]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 2]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i62230c9b63899235(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `ch_arity`, called.
pub(super) unsafe fn ic3743b887eaaf934(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v45: u32;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v58: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v59: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla(cx.fp as u64 + 8192, 368);
					v31 = lda_u32(v18, v23);
					v32 = fla(cx.fp as u64 + 19968, 368);
					v33 = (l64(a0)[first(&v23)] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words2(v31)[first(&v23)] as u32);
						ic5e5d12b3e4f0c68(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v23, 368);
						break 'b8;
					} else {
						v45 = (words2(v31)[first(&v23)] as u32);
						i01dfe16b667c1dbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla(cx.fp as u64 + 63488, 368);
						cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v23, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v23, 368);
				v51 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v67, v54, splat(2u32 as u32));
									v69 = eq64(v68, a3);
									v70 = v69;
									v71 = and_r(v63, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u32(v18, v71);
										v76 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v71, a0, v75, v54, splat(3u32 as u32));
										v78 = bsl_r(v71, eq64(v76, a4), v69);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v69;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v63, v82);
								v85 = bsl_r(v83, add_r(v55, splat(1u32 as u32)), v55);
								v86 = bic_r(v63, v22);
								v87 = any(&v86);
								if v87 {
									v89 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, v30);
									v90 = bsl_r(v86, v89, v54);
									(v53, v54, v55) = (v86, v90, v85);
									continue 'l9;
								} else {
									v58 = v85;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i53ef277a6bfbd223(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe fn ic3ac6618ddb702bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v189: u64;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	v9 = k;
	v48 = (l64(a3)[first(&v9)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v9, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 55808);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v9, v62);
		v64 = bic_r(v9, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words2(v60)[first(&v64)] as u32);
				v70 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 216);
					v129 = fla(cx.fp as u64 + 26880, 216);
					v130 = (l64(v77)[first(&v125)] as u64);
					v131 = (l64(v83)[first(&v125)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v130, v131, true);
					v133 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v125, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v125, 216);
					v136 = fla(cx.fp as u64 + 33792, 64);
					v137 = add64(v77, splat64(4u64 as u64));
					v138 = lda_u32(v137, v125);
					v139 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v138);
					v140 = fla(cx.fp as u64 + 20180, 216);
					v141 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v142 = fla(cx.fp as u64 + 35840, 64);
					v143 = (l64(v139)[first(&v125)] as u64);
					v145 = eq64(v139, splat64(v143 as u64));
					v146 = bic_r(v125, v145);
					v147 = any(&v146);
					if v147 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v139, v141);
						v151 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v125, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v143, v141);
						v155 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v125, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v125, 64);
					v159 = lda_u32(v137, v125);
					v160 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v159);
					v161 = fla(cx.fp as u64 + 20144, 216);
					v162 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
					v164 = lda_u32(add64(v162, splat64(340u64 as u64)), v125);
					v167 = bsl_r(v125, cne_r(v164, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
					v168 = and_r(v125, v167);
					v169 = any(&v168);
					if v169 {
						v171 = fla(cx.fp as u64 + 38912, 64);
						cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v168, 64);
						v173 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
						{ let a = l64(add64(v173, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v168); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v178 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v125, 64);
					v180 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					v182 = lda_u32(add64(v180, splat64(8u64 as u64)), v125);
					v185 = ceq_r(cne_r(v182, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
					v186 = and_r(v125, v185);
					v187 = any(&v186);
					if v187 {
						v189 = (l64(v160)[first(&v186)] as u64);
						i9b4356589150f304(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v186, v128, v189);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v194 = lda_u32(add64(v77, splat64(8u64 as u64)), v125);
					v195 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v194);
					v196 = (l64(v160)[first(&v125)] as u64);
					v197 = (l64(v195)[first(&v125)] as u64);
					ib812f7f2299335e5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v128, v136, v196, v197);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v125, 64);
					v200 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					v202 = lda_u32(add64(v200, splat64(8u64 as u64)), v125);
					v205 = ceq_r(cne_r(v202, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
					v206 = and_r(v125, v205);
					v207 = any(&v206);
					if v207 {
						v209 = add64(v93, splat64(372u64 as u64));
						v211 = lda_u64(add64(v160, splat64(320u64 as u64)), v206);
						sta_u32(v209, v206, (lo::<2, 4>(v211)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v125, 64);
				v217 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v219 = lda_u32(add64(v217, splat64(8u64 as u64)), v125);
				v221 = cne_r(v219, splat(0u32 as u32));
				v222 = and_r(v125, v221);
				v223 = any(&v222);
				if v223 {
					v225 = add64(v93, splat64(360u64 as u64));
					v226 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v228 = lda_u32(add64(v226, splat64(8u64 as u64)), v222);
					sta_u32(v225, v222, orr_r(splat(2147483648u32 as u32), v228));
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
		i3259dba48a1cb80f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_encsum_items`'s chunk of every lane.
pub(super) unsafe fn ic3aeeb7b3e813d33(cx: Cx) {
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
	i5397a87f2b62c3b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

