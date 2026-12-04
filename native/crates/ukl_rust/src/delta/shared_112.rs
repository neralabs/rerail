//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn if32855a46bafa569(cx: Cx) {
	let mut v12: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v185: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v190: u32;
	let mut v194: bool;
	let mut v200: u32;
	let mut v201: u32;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v208: u32;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v218: u32;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v258: R<4>;
	let mut v263: R<2>;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v261: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: u32;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: u32;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v288: u32;
	let mut v290: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: bool;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v440: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v454: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v467: u32;
	let mut v468: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v411: u32;
	let mut v386: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v395: R<4>;
	let mut v399: u32;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v402: u32;
	let mut v403: u32;
	let mut v406: u64;
	let mut v407: u32;
	let mut v409: u32;
	let mut v422: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 2]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = 0u32;
		v55 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v95 = (cx.fp as u64 + 60416);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v18, v16, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v18, v16, v98);
			v106 = v14.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v15.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v17.wrapping_add(v115);
			v117 = v18.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v45.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words2(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words2(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v165 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v166 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v92, v165);
				v167 = (cx.fp as u64 + 43520);
				{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v167 as u64) as *mut u8, 176); }
				v169 = (((v109 as u64)) as *const u64).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v12, v167, ((v169 as u32)));
				v173 = (((v106.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v174 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v92, v173);
				v176 = (((v171.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v181 = v166.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v177)) as u64)));
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v185 = 420u32.wrapping_add(4u32.wrapping_mul(v177.wrapping_add(1u32)));
				if ((v182 > 0u32)) {
					v190 = v182;
					break 'b28;
				} else {
					v190 = 1u32;
					break 'b28;
				}
			}
			v194 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v117, 2u32, ((v185.wrapping_add(44u32.wrapping_mul(v190)) as u64)));
			if ((!v194)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v118)) {
						(v200, v201) = (0u32, 0u32);
						'l33: loop {
							v206 = (((v166.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v200)) as u64))) as u64)) as *const u32).read_unaligned();
							v207 = v201.wrapping_add(v206);
							v208 = v200.wrapping_add(1u32);
							if ((v208 < v118)) {
								(v200, v201) = (v208, v207);
								continue 'l33;
							} else {
								v211 = v207;
								break 'b34;
							}
						}
					} else {
						v211 = 0u32;
						break 'b34;
					}
				}
				v212 = fla(cx.fp as u64 + 30720, 168);
				v213 = fla(cx.fp as u64 + 36096, 168);
				i66f303ba4375c33f(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v92, v171, v174, v118);
				v215 = fla(cx.fp as u64 + 55296, 168);
				cpy(at((cx.fp as u64 + 36096), iota(0), 168), at((cx.fp as u64 + 55296), iota(0), 168), &v12, 168);
				cpy(at((cx.fp as u64 + 30720), iota(0), 168), at((cx.fp as u64 + 36096), iota(0), 168), &v12, 168);
				v218 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v12, v92, v171, v118);
				if ((0u32 < v218)) {
					(v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235) = (0u32, splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), v211, splat(v46 as u32), splat(v46 as u32));
					'l39: loop {
						'b42: {
							v236 = add_r(splat(v225 as u32), v90);
							v237 = clt_r(v236, splat(v218 as u32));
							v238 = v237;
							v239 = any(&v238);
							if v239 {
								v243 = if5138b3532a3aadd(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v238, v212, v236);
								v244 = bsl_r(v238, v243, v237);
								v247 = v244;
								break 'b42;
							} else {
								v247 = v237;
								break 'b42;
							}
						}
						'b51: {
							v248 = fla(cx.fp as u64 + 42496, 8);
							v249 = v247;
							v250 = bic_r(v12, v249);
							v252 = bsl_r(v250, splat(0u32 as u32), bsl_r(v249, splat(1u32 as u32), v226));
							v253 = and_r(v90, splat(7));
							v254 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
							v255 = v91.checked_div(8u32).unwrap_or(0);
							if ((v255 <= 1u32)) {
								v258 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
								(v263, v264, v265) = (v252, 1u32, v227);
								'l45: loop {
									v266 = { let v = words2(v263); let l = words2(splat(v264 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v267 = iota(cx.lid0 % 32);
									v269 = cge_r(v267, splat(v264 as u32));
									v270 = bic_r(v12, v269);
									v272 = bsl_r(v270, v263, bsl_r(v269, v266, v265));
									v274 = cge_r(v253, splat(v264 as u32));
									v276 = bsl_r(v274, add_r(v263, v272), v263);
									v277 = v264.wrapping_shl(1u32 as u32);
									if ((v277 < 8u32)) {
										(v263, v264, v265) = (v276, v277, v272);
										continue 'l45;
									} else {
										v281 = { let v = words2(v276); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v281; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
										v283 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v276, v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v286 = fla(cx.fp as u64 + 45316, 8);
										v287 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
										v288 = (((cx.fp as u64 + 45568).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v288 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v290 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v12, 8);
										(v293, v294, v295, v296) = (v272, v228, v229, v230);
										break 'b51;
									}
								}
							} else {
								v261 = fla(cx.fp as u64 + 45568, 4);
								(v303, v304, v305) = (v252, 1u32, v228);
								'l46: loop {
									v306 = { let v = words2(v303); let l = words2(splat(v304 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v307 = iota(cx.lid0 % 32);
									v309 = cge_r(v307, splat(v304 as u32));
									v310 = bic_r(v12, v309);
									v312 = bsl_r(v310, v303, bsl_r(v309, v306, v305));
									v314 = cge_r(v253, splat(v304 as u32));
									v316 = bsl_r(v314, add_r(v303, v312), v303);
									v317 = v304.wrapping_shl(1u32 as u32);
									if ((v317 < 8u32)) {
										(v303, v304, v305) = (v316, v317, v312);
										continue 'l46;
									} else {
										'b56: {
											{ let v: R<2> = v316; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(4 * r), v.0[r]); } }
											v323 = ceq_r(v253, splat(7u32 as u32));
											v324 = any(&v323);
											if v324 {
												v328 = add64(splat64(v45 as u64), mul64(cat_w(v254, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v329 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
												{ let i = words2(v254); stj_u32(v323, v329, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b70: {
											if ((v255 <= 8u32)) {
												v337 = clt_r(v253, splat(v255 as u32));
												v338 = bic_r(v12, v337);
												v342 = ld_u32(base_on(&v337, 0u64.wrapping_add((v45 as u64))), ix_on(v337, v253), 4);
												v344 = bsl_r(v338, splat(0u32 as u32), bsl_r(v337, v342, v229));
												(v354, v355, v356) = (v344, 1u32, v230);
												'l62: loop {
													v357 = { let v = words2(v354); let l = words2(splat(v355 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v359 = cge_r(v307, splat(v355 as u32));
													v360 = bic_r(v12, v359);
													v362 = bsl_r(v360, v354, bsl_r(v359, v357, v356));
													v364 = cge_r(v253, splat(v355 as u32));
													v366 = bsl_r(v364, add_r(v354, v362), v354);
													v367 = v355.wrapping_shl(1u32 as u32);
													if ((v367 < 8u32)) {
														(v354, v355, v356) = (v366, v367, v362);
														continue 'l62;
													} else {
														v371 = fla(cx.fp as u64 + 45312, 8);
														v372 = sub_r(v366, v344);
														v374 = { let v = words2(v372); let l = words2(and_r(v254, splat(7u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v375 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v374, v375), v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v379 = fla(cx.fp as u64 + 45316, 8);
														v380 = { let v = words2(v366); let l = words2(splat(7u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v380, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v347, v348) = (v344, v362);
														break 'b70;
													}
												}
											} else {
												'b69: {
													if v121 {
														'b73: {
															if v121 {
																if ((0u32 < v255)) {
																	(v402, v403) = (0u32, 0u32);
																	'l74: loop {
																		v406 = v45.wrapping_add((((v402 as u64)).wrapping_mul(4u64)));
																		v407 = (((v406 as u64)) as *const u32).read_unaligned();
																		(((v406 as u64)) as *mut u32).write_unaligned(v403);
																		v409 = v403.wrapping_add(v407);
																		if v121 {
																			v422 = v402.wrapping_add(1u32);
																			if v121 {
																				if ((v422 < v255)) {
																					(v402, v403) = (v422, v409);
																					continue 'l74;
																				} else {
																					v411 = v409;
																					break 'b73;
																				}
																			} else {
																				v411 = v409;
																				break 'b73;
																			}
																		} else {
																			v411 = v409;
																			break 'b73;
																		}
																	}
																} else {
																	v411 = 0u32;
																	break 'b73;
																}
															} else {
																v411 = 0u32;
																break 'b73;
															}
														}
														(((v45.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v411);
														break 'b69;
													} else {
														break 'b69;
													}
												}
												v386 = fla(cx.fp as u64 + 45312, 8);
												v390 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v254, 4);
												v391 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v390, v391), v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v395 = fla(cx.fp as u64 + 45316, 8);
												v399 = (((v45.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v399 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v347, v348) = (v229, v230);
												break 'b70;
											}
										}
										v350 = fla(cx.fp as u64 + 45312, 8);
										v351 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v12, 8);
										(v293, v294, v295, v296) = (v227, v312, v347, v348);
										break 'b51;
									}
								}
							}
						}
						'b57: {
							v297 = fla(cx.fp as u64 + 46592, 8);
							v298 = fla(cx.fp as u64 + 42752, 8);
							cpy(at((cx.fp as u64 + 42752), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v12, 8);
							cpy(at((cx.fp as u64 + 42496), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v12, 8);
							v301 = any(&v249);
							if v301 {
								v430 = bsl_r(v249, splat(v185 as u32), v231);
								v431 = (((v181 as u64)) as *const u32).read_unaligned();
								v432 = bsl_r(v249, splat(v431 as u32), v232);
								v434 = add_r(v430, mul_r(splat(36u32 as u32), v432));
								v435 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v440 = add_r(v434, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v233 as u32), v435)), splat(0u32 as u32))));
								{ let i = words2(v440); stj_u32(v249, splat(v118 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v444 = bsl_r(v249, splat(v185 as u32), v234);
								v445 = (((v181 as u64)) as *const u32).read_unaligned();
								v446 = bsl_r(v249, splat(v445 as u32), v235);
								v448 = add_r(v444, mul_r(splat(36u32 as u32), v446));
								v449 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v454 = add_r(v448, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v233 as u32), v449)), splat(1u32 as u32))));
								{ let i = words2(v454); stj_u32(v249, v236, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v460, v461, v462, v463) = (v430, v432, v444, v446);
								break 'b57;
							} else {
								(v460, v461, v462, v463) = (v231, v232, v234, v235);
								break 'b57;
							}
						}
						v464 = fla(cx.fp as u64 + 42500, 8);
						v465 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v466 = (((cx.fp as u64 + 42500).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v467 = v233.wrapping_add(v466);
						v468 = v225.wrapping_add(v91);
						if ((v468 < v218)) {
							(v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235) = (v468, v252, v293, v294, v295, v296, v460, v461, v467, v462, v463);
							continue 'l39;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `ix_place`, called.
pub(super) unsafe fn if33351fa98756e13(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v97: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = a4.wrapping_mul(16u32);
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v12 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v12 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), splat(v12 as u32));
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, splat(v12 as u32)), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), splat(a4 as u32));
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, splat(a4 as u32)), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i25514e3ad45fcf4f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, splat(a4 as u32)), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `runs_get`, called.
pub(super) unsafe fn if338e60b710b9b91(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `ix_rank`, called.
pub(super) unsafe fn if33f61e139eb7ef2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v23: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i25514e3ad45fcf4f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `ch_stratum`, called.
pub(super) unsafe fn if3452b080774dab5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(204u64 as u64));
			v14 = lda_u32(v13, v0);
			v16 = ceq_r(v14, splat(4294967295u32 as u32));
			v17 = and_r(v0, v16);
			v18 = bic_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v25 = lda_u32(v13, v18);
					v26 = (words2(v25)[first(&v18)] as u32);
					v27 = i8d807401b58f4762(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v18, a0, v26, 0u32, a1);
					v29 = ceq_r(v27, splat(4294967295u32 as u32));
					v30 = bic_r(v18, v29);
					v31 = any(&v30);
					if v31 {
						v34 = lda_u32(v13, v30);
						v35 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v30, a0, v34, v27, splat(1u32 as u32));
						v37 = bsl_r(v30, (lo::<2, 4>(v35)), splat(4294967295u32 as u32));
						v40 = v37;
						break 'b8;
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v41 = bsl_r(v18, v40, splat(4294967295u32 as u32));
				v23 = v41;
				break 'b5;
			} else {
				v23 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v21 = i2e11740be06a57b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn if35cb3ad718355b8(cx: Cx) {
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
	i80da998baa9a8539(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `pl_fold`, called.
pub(super) unsafe fn if38c6eaf4d93cfb1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>) {
	let mut v10: R<2>;
	let mut v29: u64;
	let mut v41: i64;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v173: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v350: bool;
	let mut v255: bool;
	let mut v241: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v345: R<2>;
	let mut v365: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v380: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v310: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v332: R<2>;
	let mut v336: R<4>;
	let mut v340: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v409: R<2>;
	let mut v307: R<2>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v410: bool;
	let mut v431: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v495: R<2>;
	let mut v436: bool;
	let mut v500: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v438: R<2>;
	let mut v528: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v535: R<4>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v530: R<4>;
	let mut v531: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v552: R<2>;
	let mut v557: R<2>;
	let mut v558: R<4>;
	let mut v559: u32;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v472: R<2>;
	let mut v473: u32;
	let mut v474: R<4>;
	let mut v476: R<2>;
	let mut v479: R<2>;
	let mut v575: R<4>;
	let mut v577: R<4>;
	let mut v580: R<4>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v623: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v599: R<4>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v634: R<4>;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v484: R<2>;
	let mut v640: R<2>;
	v10 = k;
	v29 = 0u64;
	v41 = 0i64;
	v46 = (l64(a0)[first(&v10)] as u64);
	v48 = eq64(a0, splat64(v46 as u64));
	v49 = bic_r(v10, v48);
	v50 = (l64(a1)[first(&v10)] as u64);
	v52 = eq64(a1, splat64(v50 as u64));
	v53 = bic_r(v10, v52);
	v54 = orr_r(v49, v53);
	v55 = (l64(a2)[first(&v10)] as u64);
	v57 = eq64(a2, splat64(v55 as u64));
	v58 = bic_r(v10, v57);
	v59 = orr_r(v54, v58);
	v60 = (l64(a3)[first(&v10)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v10, v62);
	v64 = orr_r(v59, v63);
	v65 = any(&v64);
	if v65 {
		v68 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
		v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v10);
		v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v10);
		v78 = add64(a3, cat_w(add_r(v68, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v78, v10, splat(0u32 as u32));
		v83 = lda_u32(add64(a1, cat_w(add_r(v75, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v87 = lda_u32(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v91 = lda_u32(add64(a1, cat_w(add_r(v75, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v95 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
		v96 = ceq_r(v87, splat(0u32 as u32));
		v97 = v96;
		v98 = bic_r(v10, v97);
		v104 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v91)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v98);
		v107 = orr_r(v96, cne_r(v104, splat(0u32 as u32)));
		v108 = and_r(v10, v107);
		v109 = bic_r(v10, v108);
		v110 = any(&v109);
		if v110 {
			'b7: {
				v114 = fla(cx.fp as u64 + 9472, 64);
				v115 = fla(cx.fp as u64 + 11520, 64);
				v116 = (l64(a0)[first(&v109)] as u64);
				v118 = eq64(a0, splat64(v116 as u64));
				v119 = bic_r(v109, v118);
				v120 = (l64(a1)[first(&v109)] as u64);
				v122 = eq64(a1, splat64(v120 as u64));
				v123 = bic_r(v109, v122);
				v124 = orr_r(v119, v123);
				v125 = (l64(a2)[first(&v109)] as u64);
				v127 = eq64(a2, splat64(v125 as u64));
				v128 = bic_r(v109, v127);
				v129 = orr_r(v124, v128);
				v130 = (l64(a3)[first(&v109)] as u64);
				v132 = eq64(a3, splat64(v130 as u64));
				v133 = bic_r(v109, v132);
				v134 = orr_r(v129, v133);
				v135 = any(&v134);
				if v135 {
					i9c9fcaf81e5b104f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v109, a0, a1, a2, a3, a4, v75);
					v139 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v109, 64);
					break 'b7;
				} else {
					ia7ea4818c84da078(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v109, v116, v120, v125, v130, a4, v75);
					v143 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 11520), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v109, 64);
					break 'b7;
				}
			}
			cpy(at((cx.fp as u64 + 9472), iota(0), 64), at((cx.fp as u64 + 11520), iota(0), 64), &v109, 64);
			v147 = add_r(v68, splat(424u32 as u32));
			v151 = lda_u32(add64(a3, cat_w(add_r(v147, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
			v153 = ne64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
			v157 = lda_u32(add64(a3, cat_w(add_r(v147, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
			v158 = add_r(v75, splat(48u32 as u32));
			(v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170) = (v109, splat(0u32 as u32), splat64(v29 as u64), splat64(v29 as u64), splat64(0u64 as u64), splat64(v29 as u64), v158, splat64(v41 as u64), splat64(v41 as u64), splat64(v29 as u64), splat64(v29 as u64));
			'l8: loop {
				'b13: {
					v171 = any(&v160);
					if v171 {
						v175 = clt_r(v161, v95);
						v176 = clt_r(v161, splat(64u32 as u32));
						v178 = and_r(v175, v176);
						v179 = and_r(v160, v178);
						v180 = any(&v179);
						if v180 {
							'b18: {
								v183 = v176;
								v184 = and_r(v179, v183);
								v185 = bic_r(v179, v183);
								v186 = mul_r(splat(4u32 as u32), v161);
								v190 = lda_u32(add64(a3, cat_w(add_r(v147, v186), R([vdupq_n_u32(0); 2]))), v184);
								v193 = bsl_w(v185, splat64(0u64 as u64), bsl_w(v184, cat_w(v190, R([vdupq_n_u32(0); 2])), v162));
								v194 = bsl_w(v179, v193, v163);
								v199 = lda_u32(add64(a3, cat_w(add_r(add_r(v68, splat(680u32 as u32)), v186), R([vdupq_n_u32(0); 2]))), v179);
								v200 = cat_w(v199, R([vdupq_n_u32(0); 2]));
								v202 = lt64(splat64(0u64 as u64), v194);
								v203 = and_r(v179, v202);
								v204 = any(&v203);
								if v204 {
									v207 = add64(v194, v200);
									v209 = v164;
									v210 = add64(v209, v207);
									v212 = lt64(v210, v209);
									v213 = and_r(v203, v212);
									v214 = bic_r(v203, v212);
									v216 = bsl_w(v214, v210, bsl_w(v213, splat64(18446744073709551615u64 as u64), v165));
									v217 = bsl_w(v203, v216, v164);
									v221 = lda_u32(add64(a1, cat_w(add_r(v166, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v203);
									v223 = sx64(v221);
									v227 = lda_u32(add64(a1, cat_w(add_r(v166, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v203);
									v229 = sx64(v227);
									(v250, v251, v252, v253, v254) = (v203, splat(0u32 as u32), splat(4294967295u32 as u32), v167, v168);
									'l17: loop {
										'b30: {
											v255 = any(&v250);
											if v255 {
												v266 = fla(cx.fp as u64 + 9524, 64);
												v267 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
												v268 = clt_r(v251, v267);
												v271 = and_r(v268, ceq_r(v252, splat(4294967295u32 as u32)));
												v272 = and_r(v250, v271);
												v273 = any(&v272);
												if v273 {
													'b40: {
														v276 = fla(cx.fp as u64 + 9496, 64);
														v277 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 64);
														v278 = fla(cx.fp as u64 + 9504, 64);
														v279 = ld_u64(((cx.fp as u64 + 9504)) as *const u8, iota(0), 64);
														v280 = i18790de26ed1f886(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v272, a0, v277, v279, v251);
														v281 = add64(a0, splat64(180u64 as u64));
														v282 = lda_u32(v281, v272);
														v283 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v272, a0, v282, v280, splat(2u32 as u32));
														v284 = bsl_w(v272, v283, v253);
														v285 = eq64(v284, v223);
														v286 = v285;
														v287 = and_r(v272, v286);
														v288 = any(&v287);
														if v288 {
															v291 = lda_u32(v281, v287);
															v292 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v287, a0, v291, v280, splat(3u32 as u32));
															v293 = bsl_w(v287, v292, v254);
															v295 = bsl_r(v287, eq64(v293, v229), v285);
															(v298, v299) = (v295, v293);
															break 'b40;
														} else {
															(v298, v299) = (v285, v254);
															break 'b40;
														}
													}
													v300 = v298;
													v301 = and_r(v272, v300);
													v302 = bsl_r(v301, v251, v252);
													v303 = bic_r(v272, v108);
													v304 = any(&v303);
													if v304 {
														v307 = bsl_r(v303, add_r(v251, splat(1u32 as u32)), v251);
														(v250, v251, v252, v253, v254) = (v303, v307, v302, v284, v299);
														continue 'l17;
													} else {
														(v257, v258, v259) = (v302, v284, v299);
														break 'b30;
													}
												} else {
													(v257, v258, v259) = (v252, v253, v254);
													break 'b30;
												}
											} else {
												(v257, v258, v259) = (v252, v253, v254);
												break 'b30;
											}
										}
										v260 = bic_r(v203, v108);
										v262 = cne_r(v257, splat(4294967295u32 as u32));
										v263 = and_r(v260, v262);
										v264 = any(&v263);
										if v264 {
											v310 = add_r(v68, splat(936u32 as u32));
											v314 = add64(a3, cat_w(add_r(v310, mul_r(splat(8u32 as u32), v257)), R([vdupq_n_u32(0); 2])));
											v315 = add_r(v161, splat(1u32 as u32));
											v317 = clt_r(v315, splat(64u32 as u32));
											v318 = and_r(v263, v317);
											v319 = bic_r(v263, v317);
											v324 = lda_u32(add64(a3, cat_w(add_r(v147, mul_r(splat(4u32 as u32), v315)), R([vdupq_n_u32(0); 2]))), v318);
											v327 = bsl_w(v319, splat64(0u64 as u64), bsl_w(v318, cat_w(v324, R([vdupq_n_u32(0); 2])), v169));
											v328 = bsl_w(v263, v327, v170);
											v329 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v263, v328, 65536u64);
											sta_u64(v314, v263, bsl_w(v263, { let w0 = l64(v329); let w1 = l64(v194); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
											v332 = add_r(v68, splat(1448u32 as u32));
											v336 = add64(a3, cat_w(add_r(v332, mul_r(splat(4u32 as u32), v257)), R([vdupq_n_u32(0); 2])));
											v340 = lda_u32(add64(a1, cat_w(add_r(v166, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v263);
											sta_u32(v336, v263, v340);
											(v232, v233, v234, v235, v236, v237) = (v217, v216, v258, v259, v327, v328);
											break 'b18;
										} else {
											(v232, v233, v234, v235, v236, v237) = (v217, v216, v258, v259, v169, v170);
											break 'b18;
										}
									}
								} else {
									(v232, v233, v234, v235, v236, v237) = (v164, v165, v167, v168, v169, v170);
									break 'b18;
								}
							}
							v241 = lda_u32(add64(a1, cat_w(add_r(v166, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v179);
							v246 = bsl_r(v179, add_r(v166, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v241)))), v166);
							v247 = bic_r(v179, v108);
							v248 = any(&v247);
							if v248 {
								v345 = bsl_r(v247, add_r(v161, splat(1u32 as u32)), v161);
								(v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170) = (v247, v345, v193, v194, v232, v233, v246, v234, v235, v236, v237);
								continue 'l8;
							} else {
								v173 = v232;
								break 'b13;
							}
						} else {
							v173 = v164;
							break 'b13;
						}
					} else {
						v173 = v164;
						break 'b13;
					}
				}
				(v348, v349) = (v109, splat(0u32 as u32));
				'l16: loop {
					'b27: {
						v350 = any(&v348);
						if v350 {
							v357 = clt_r(v349, add_r(v95, splat(1u32 as u32)));
							v360 = and_r(v357, clt_r(v349, splat(64u32 as u32)));
							v361 = and_r(v348, v360);
							v362 = any(&v361);
							if v362 {
								v365 = mul_r(splat(4u32 as u32), v349);
								sta_u32(add64(a3, cat_w(add_r(v147, v365), R([vdupq_n_u32(0); 2]))), v361, splat(0u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(add_r(v68, splat(680u32 as u32)), v365), R([vdupq_n_u32(0); 2]))), v361, splat(0u32 as u32));
								v375 = bic_r(v361, v108);
								v376 = any(&v375);
								if v376 {
									v380 = bsl_r(v375, add_r(v349, splat(1u32 as u32)), v349);
									(v348, v349) = (v375, v380);
									continue 'l16;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					'b39: {
						v352 = v153;
						v353 = and_r(v109, v352);
						v354 = any(&v353);
						if v354 {
							sta_u32(add64(a3, cat_w(add_r(v68, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v353, v157);
							sta_u64(add64(a3, cat_w(add_r(v68, splat(408u32 as u32)), R([vdupq_n_u32(0); 2]))), v353, v173);
							break 'b39;
						} else {
							break 'b39;
						}
					}
					'b47: {
						v396 = lda_u32(add64(a3, cat_w(add_r(v68, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
						v398 = ceq_r(v396, splat(0u32 as u32));
						v399 = and_r(v109, v398);
						v400 = bic_r(v109, v398);
						v401 = any(&v399);
						if v401 {
							'b48: {
								v404 = cne_r(v83, splat(4294967295u32 as u32));
								v405 = and_r(v399, v404);
								v406 = any(&v405);
								if v406 {
									v412 = fla(cx.fp as u64 + 15360, 4);
									v413 = fla(cx.fp as u64 + 15616, 4);
									v414 = ic236b020cb154de4(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v405, a0, v114, v83, v412, v413);
									v415 = cne_r(v414, splat(4294967295u32 as u32));
									v416 = v415;
									v417 = and_r(v405, v416);
									v418 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(4 * r))));
									v420 = and_r(v415, cne_r(v418, splat(4294967295u32 as u32)));
									v421 = v420;
									v422 = and_r(v405, v421);
									v423 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15616)) as *const u32).add(4 * r))));
									v424 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
									v427 = bsl_r(v405, and_r(v420, cne_r(v423, v424)), splat(if false { u32::MAX } else { 0 }));
									v430 = v427;
									break 'b48;
								} else {
									v430 = splat(if false { u32::MAX } else { 0 });
									break 'b48;
								}
							}
							v431 = fla(cx.fp as u64 + 15360, 4);
							{ let i = words2(iota(0)); stj_u32(v399, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v434, v435) = (v399, v430);
							'l51: loop {
								'b62: {
									v436 = any(&v434);
									if v436 {
										v444 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
										v445 = fla(cx.fp as u64 + 9524, 64);
										v446 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
										v447 = clt_r(v444, v446);
										v450 = and_r(v447, ceq_r(v435, R([vdupq_n_u32(0); 2])));
										v451 = and_r(v434, v450);
										v452 = any(&v451);
										if v452 {
											'b70: {
												v455 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
												v456 = cne_r(v455, v83);
												v457 = v456;
												v458 = and_r(v451, v457);
												v459 = any(&v458);
												if v459 {
													v462 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
													v463 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v458, a0, v114, v462);
													v464 = bsl_r(v458, v463, v456);
													v467 = v464;
													break 'b70;
												} else {
													v467 = v456;
													break 'b70;
												}
											}
											'b82: {
												v468 = v467;
												v469 = and_r(v451, v468);
												v470 = any(&v469);
												if v470 {
													v472 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
													v473 = (((cx.fp as u64 + 15360).wrapping_add(first(&v469) as u64 * 4)) as *const u32).read_unaligned();
													v474 = ie1e1d4a204eebf0e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v469, a0, v114, v473);
													v476 = bsl_r(v469, lt64(splat64(0u64 as u64), v474), v467);
													v479 = v476;
													break 'b82;
												} else {
													v479 = v467;
													break 'b82;
												}
											}
											v480 = bsl_r(v451, v479, v435);
											v481 = bic_r(v451, v108);
											v482 = any(&v481);
											if v482 {
												v484 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 15360)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stj_u32(v481, add_r(v484, splat(1u32 as u32)), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v434, v435) = (v481, v480);
												continue 'l51;
											} else {
												v438 = v480;
												break 'b62;
											}
										} else {
											v438 = v435;
											break 'b62;
										}
									} else {
										v438 = v435;
										break 'b62;
									}
								}
								v439 = bic_r(v399, v108);
								v440 = v438;
								v441 = and_r(v439, v440);
								v442 = bsl_r(v441, splat(1u32 as u32), splat(0u32 as u32));
								v409 = v442;
								break 'b47;
							}
						} else {
							v409 = splat(0u32 as u32);
							break 'b47;
						}
					}
					'b54: {
						v410 = any(&v400);
						if v410 {
							v490 = cne_r(v396, splat(4u32 as u32));
							v491 = and_r(v400, v490);
							v492 = any(&v491);
							if v492 {
								v500 = lda_u64(add64(a3, cat_w(add_r(v68, splat(408u32 as u32)), R([vdupq_n_u32(0); 2]))), v491);
								v504 = lda_u64(add64(a3, cat_w(add_r(v68, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v491);
								v505 = v504;
								v509 = lda_u32(add64(a3, cat_w(add_r(v68, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v491);
								v510 = cat_w(v509, R([vdupq_n_u32(0); 2]));
								v511 = v505;
								v513 = lt64(splat64(1u64 as u64), v510);
								v514 = bic_r(v491, v513);
								v516 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v491, v511, bsl_w(v514, splat64(1u64 as u64), v510));
								v518 = lt64(splat64(1u64 as u64), v500);
								v519 = bic_r(v491, v518);
								v520 = bsl_w(v519, splat64(1u64 as u64), v500);
								(v523, v524, v525, v526, v527) = (v491, splat(0u32 as u32), v520, splat64(v29 as u64), splat(if false { u32::MAX } else { 0 }));
								'l57: loop {
									'b69: {
										v528 = any(&v523);
										if v528 {
											v535 = fla(cx.fp as u64 + 9524, 64);
											v536 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 64);
											v538 = clt_r(v524, v536);
											v539 = and_r(v523, v538);
											v540 = any(&v539);
											if v540 {
												'b79: {
													v543 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v539, a0, v114, v524);
													v545 = ceq_r(v543, R([vdupq_n_u32(0); 2]));
													v546 = and_r(v539, v545);
													v547 = bic_r(v539, v546);
													v548 = bic_r(v547, v108);
													v549 = any(&v548);
													if v549 {
														'b83: {
															v552 = add_r(v68, splat(152u32 as u32));
															v557 = lda_u32(add64(a3, cat_w(add_r(v552, mul_r(splat(4u32 as u32), v524)), R([vdupq_n_u32(0); 2]))), v548);
															v558 = cat_w(v557, R([vdupq_n_u32(0); 2]));
															v559 = (words2(v524)[first(&v548)] as u32);
															v560 = ie1e1d4a204eebf0e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v548, a0, v114, v559);
															v561 = lt64(splat64(0u64 as u64), v558);
															v564 = and_r(v561, lt64(v558, v560));
															v565 = and_r(v548, v564);
															v566 = any(&v565);
															if v566 {
																v575 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v565, v525, v560);
																v577 = bsl_w(v565, bsl_w(v565, { let w0 = l64(v575); let w1 = l64(v558); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v525);
																v580 = v577;
																break 'b83;
															} else {
																v580 = v525;
																break 'b83;
															}
														}
														v581 = eq64(v500, splat64(0u64 as u64));
														v582 = v581;
														v583 = and_r(v548, v582);
														v588 = lda_u8(add64(a3, cat_w(add_r(add_r(v68, splat(88u32 as u32)), v524), R([vdupq_n_u32(0); 2]))), v583);
														v591 = and_r(v581, cne_r(v588, splat(0u32 as u32)));
														v592 = v591;
														v593 = and_r(v548, v592);
														v595 = lt64(splat64(1u64 as u64), v558);
														v596 = and_r(v593, v595);
														v597 = bic_r(v593, v595);
														v599 = bsl_w(v597, splat64(1u64 as u64), bsl_w(v596, v558, v526));
														v603 = and_r(v591, ge64(v560, mul64(splat64(2u64 as u64), v599)));
														v604 = and_r(v548, v603);
														v605 = bsl_r(v604, splat(if true { u32::MAX } else { 0 }), v527);
														(v569, v570, v571) = (v580, v599, v605);
														break 'b79;
													} else {
														(v569, v570, v571) = (v525, v526, v527);
														break 'b79;
													}
												}
												v572 = bic_r(v539, v108);
												v573 = any(&v572);
												if v573 {
													v608 = bsl_r(v572, add_r(v524, splat(1u32 as u32)), v524);
													(v523, v524, v525, v526, v527) = (v572, v608, v569, v570, v571);
													continue 'l57;
												} else {
													(v530, v531) = (v569, v571);
													break 'b69;
												}
											} else {
												(v530, v531) = (v525, v527);
												break 'b69;
											}
										} else {
											(v530, v531) = (v525, v527);
											break 'b69;
										}
									}
									v532 = bic_r(v491, v108);
									v533 = any(&v532);
									if v533 {
										'b88: {
											v611 = and_r(v532, v352);
											v612 = any(&v611);
											if v612 {
												'b91: {
													v615 = lt64(v516, splat64(250u64 as u64));
													v617 = and_r(v615, ge64(v500, splat64(250u64 as u64)));
													v618 = v617;
													v619 = bic_r(v611, v618);
													v620 = any(&v619);
													if v620 {
														v634 = i2dd8b019febc47f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v619, 8u64, v516);
														v636 = bsl_r(v619, lt64(v634, v500), v617);
														v639 = v636;
														break 'b91;
													} else {
														v639 = v617;
														break 'b91;
													}
												}
												v640 = bsl_r(v611, v639, v153);
												v623 = v640;
												break 'b88;
											} else {
												v623 = v153;
												break 'b88;
											}
										}
										v624 = v623;
										v625 = and_r(v532, v624);
										v626 = bic_r(v532, v624);
										v627 = bsl_r(v625, splat(2u32 as u32), v409);
										v630 = orr_r(ge64(v530, splat64(250u64 as u64)), v531);
										v631 = and_r(v626, v630);
										v632 = bsl_r(v631, splat(1u32 as u32), v627);
										v495 = v632;
										break 'b54;
									} else {
										v495 = v409;
										break 'b54;
									}
								}
							} else {
								v495 = v409;
								break 'b54;
							}
						} else {
							v495 = v409;
							break 'b54;
						}
					}
					if v110 {
						sta_u32(v78, v109, v495);
						return ;
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	} else {
		i63058bc887d36920(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v46, v50, v55, v60, a4);
		return ;
	}
}

/// `runs_set`, called.
pub(super) unsafe fn if3928362ccaefdd4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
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

/// `text_hex`, called.
pub(super) unsafe fn if39de3d45a92d5c4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v38: R<2>;
	let mut v47: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v102: R<2>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 2]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<2, 4>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `reach`, called.
pub(super) unsafe fn if3c3f1fec38a7e9d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `delta_guard_inner`, called.
pub(super) unsafe fn if3c5fc5b4dad1504(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<2>) {
	let mut v5: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v110: R<2>;
	let mut v127: R<4>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v190: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v200: R<2>;
	let mut v204: R<2>;
	v5 = k;
	v48 = (l64(a1)[first(&v5)] as u64);
	v50 = eq64(a1, splat64(v48 as u64));
	v51 = bic_r(v5, v50);
	v52 = any(&v51);
	if v52 {
		v55 = cne_r(a24, splat(0u32 as u32));
		v56 = and_r(v5, v55);
		v57 = bic_r(v5, v56);
		v58 = any(&v57);
		if v58 {
			v62 = fla(cx.fp as u64 + 7680, 176);
			v63 = fla(cx.fp as u64 + 13312, 176);
			ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v57, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
			v65 = (cx.fp as u64 + 38400);
			cpy(at((cx.fp as u64 + 13312), iota(0), 176), [(v65 as u64); 8], &v57, 176);
			cpy(at((cx.fp as u64 + 7680), iota(0), 176), at((cx.fp as u64 + 13312), iota(0), 176), &v57, 176);
			v68 = lda_u32(a1, v57);
			v69 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v57, v62, v68);
			v70 = fla(cx.fp as u64 + 19200, 32);
			zro(at((cx.fp as u64 + 19200), iota(0), 32), &v57, 32);
			v73 = lda_u32(add64(a1, splat64(16u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v73, |j| (((cx.fp as u64 + 19200)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v75 = fla(cx.fp as u64 + 19204, 32);
			v77 = lda_u32(add64(a1, splat64(20u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v77, |j| (((cx.fp as u64 + 19204)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v79 = fla(cx.fp as u64 + 19208, 32);
			v81 = lda_u32(add64(a1, splat64(24u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v81, |j| (((cx.fp as u64 + 19208)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v83 = fla(cx.fp as u64 + 19212, 32);
			v85 = lda_u32(add64(a1, splat64(28u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v85, |j| (((cx.fp as u64 + 19212)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 19216, 32);
			v89 = lda_u32(add64(a1, splat64(32u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v89, |j| (((cx.fp as u64 + 19216)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v91 = fla(cx.fp as u64 + 19220, 32);
			v93 = lda_u32(add64(a1, splat64(36u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v93, |j| (((cx.fp as u64 + 19220)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 19224, 32);
			v97 = lda_u32(add64(a1, splat64(40u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v97, |j| (((cx.fp as u64 + 19224)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v99 = fla(cx.fp as u64 + 19228, 32);
			v101 = lda_u32(add64(a1, splat64(44u64 as u64)), v57);
			{ let i = words2(iota(0)); stj_u32(v57, v101, |j| (((cx.fp as u64 + 19228)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			(v105, v106, v107) = (v57, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
			'l5: loop {
				'b10: {
					v108 = any(&v105);
					if v108 {
						v118 = lda_u32(add64(a1, splat64(4u64 as u64)), v105);
						v119 = clt_r(v106, v118);
						v122 = and_r(v119, clt_r(v106, splat(8u32 as u32)));
						v123 = and_r(v105, v122);
						v124 = any(&v123);
						if v124 {
							v127 = add64(v69, splat64(320u64 as u64));
							v131 = lda_u32(add64(v70, mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v123);
							v135 = lda_u32(add64(v127, cat_w(mul_r(splat(4u32 as u32), v131), R([vdupq_n_u32(0); 2]))), v123);
							v137 = and_r(cne_r(v135, splat(0u32 as u32)), splat(1));
							v139 = lda_u32(add64(a1, splat64(8u64 as u64)), v123);
							v145 = ceq_r(v137, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
							v146 = and_r(v123, v145);
							v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v107);
							v148 = bic_r(v123, v56);
							v149 = any(&v148);
							if v149 {
								v153 = bsl_r(v148, add_r(v106, splat(1u32 as u32)), v106);
								(v105, v106, v107) = (v148, v153, v147);
								continue 'l5;
							} else {
								v110 = v147;
								break 'b10;
							}
						} else {
							v110 = v107;
							break 'b10;
						}
					} else {
						v110 = v107;
						break 'b10;
					}
				}
				v111 = v110;
				v112 = and_r(v57, v111);
				v113 = orr_r(v56, v112);
				v114 = bic_r(v57, v113);
				v115 = any(&v114);
				if v115 {
					(v158, v159) = (v114, splat(0u32 as u32));
					'l15: loop {
						v160 = any(&v158);
						if v160 {
							v163 = lda_u32(add64(a1, splat64(12u64 as u64)), v158);
							v165 = clt_r(v159, v163);
							v166 = and_r(v158, v165);
							v167 = any(&v166);
							if v167 {
								(v172, v173) = (v166, splat(0u32 as u32));
								'l20: loop {
									'b25: {
										v174 = any(&v172);
										if v174 {
											v180 = clt_r(v173, splat(32u32 as u32));
											v181 = and_r(v172, v180);
											v182 = any(&v181);
											if v182 {
												v190 = add_r(add_r(mul_r(v159, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), splat(32u32 as u32)), v173);
												{ let i = words2(v190); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v195 = bic_r(v181, v113);
												v196 = any(&v195);
												if v196 {
													v200 = bsl_r(v195, add_r(v173, splat(1u32 as u32)), v173);
													(v172, v173) = (v195, v200);
													continue 'l20;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
									v176 = bic_r(v166, v113);
									v177 = any(&v176);
									if v177 {
										v204 = bsl_r(v176, add_r(v159, splat(1u32 as u32)), v159);
										(v158, v159) = (v176, v204);
										continue 'l15;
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
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		ib31a65f9b3fce6d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, v48, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24);
		return ;
	}
}

/// `wave_seed_open_inner`, called.
pub(super) unsafe fn if3f3ba0030f33e52(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v19: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v216: u64;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v268: u64;
	let mut v269: bool;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v248: R<2>;
	let mut v251: u32;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v260: u32;
	v19 = k;
	v63 = (l64(a3)[first(&v19)] as u64);
	v65 = eq64(a3, splat64(v63 as u64));
	v66 = bic_r(v19, v65);
	v67 = any(&v66);
	if v67 {
		v69 = (cx.fp as u64 + 7936);
		v70 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v72 = (cx.fp as u64 + 39424);
		{ let f = [(v72 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v70 as u64) as *mut u8, 176); }
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v69 as u64) as *mut u8, 176); }
		v75 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a5, a3, a27);
		v77 = ceq_r(v75, splat(4294967295u32 as u32));
		v78 = and_r(v19, v77);
		v79 = bic_r(v19, v78);
		v80 = any(&v79);
		if v80 {
			'b7: {
				v84 = (words2(v75)[first(&v79)] as u32);
				v85 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v79, a5, a3, v84);
				v87 = lda_u32(add64(a3, splat64(12u64 as u64)), v79);
				v92 = bsl_w(v79, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v75, v87), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v79);
				v98 = bsl_w(v79, add64(splat64(a2 as u64), cat_w(mul_r(v75, v94), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v104 = mul64(cat_w(mul_r(v75, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v106 = bsl_w(v79, add64(splat64(a4 as u64), v104), splat64(a4 as u64));
				v108 = bsl_w(v79, add64(splat64(a5 as u64), v104), splat64(a5 as u64));
				v111 = add_r(mul_r(sub_r(splat(a27 as u32), v85), splat(8u32 as u32)), a28);
				v112 = lda_u32(a3, v79);
				v117 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(0u32 as u32), v112), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v79);
				v118 = cge_r(v111, v117);
				v119 = v118;
				v120 = bic_r(v79, v119);
				v121 = any(&v120);
				if v121 {
					v125 = lda_u32(add64(v108, splat64(360u64 as u64)), v120);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = bic_r(v120, v127);
					v130 = lda_u32(add64(v108, splat64(364u64 as u64)), v128);
					v133 = bsl_r(v120, orr_r(v126, cne_r(v130, splat(0u32 as u32))), v118);
					v136 = v133;
					break 'b7;
				} else {
					v136 = v118;
					break 'b7;
				}
			}
			v137 = v136;
			v138 = and_r(v79, v137);
			v139 = orr_r(v78, v138);
			v140 = bic_r(v79, v139);
			v141 = any(&v140);
			if v141 {
				'b13: {
					v144 = lda_u32(add64(v92, splat64(12u64 as u64)), v140);
					v145 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v144);
					v147 = lda_u32(add64(v98, splat64(4u64 as u64)), v140);
					v149 = cne_r(v147, splat(0u32 as u32));
					v150 = and_r(v140, v149);
					v151 = any(&v150);
					if v151 {
						sta_u32(add64(v145, splat64(320u64 as u64)), v150, splat(0u32 as u32));
						sta_u32(add64(v145, splat64(324u64 as u64)), v150, splat(0u32 as u32));
						sta_u64(add64(v145, splat64(328u64 as u64)), v150, splat64(0u64 as u64));
						sta_u64(add64(v145, splat64(336u64 as u64)), v150, splat64(0u64 as u64));
						sta_u64(add64(v145, splat64(344u64 as u64)), v150, splat64(0u64 as u64));
						sta_u64(add64(v145, splat64(376u64 as u64)), v150, splat64(0u64 as u64));
						v166 = add64(v145, splat64(352u64 as u64));
						v168 = lda_u32(add64(v98, splat64(12u64 as u64)), v150);
						v170 = cne_r(v168, splat(0u32 as u32));
						v171 = bic_r(v150, v170);
						sta_u32(v166, v150, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)));
						sta_u32(add64(v145, splat64(356u64 as u64)), v150, splat(0u32 as u32));
						sta_u32(add64(v145, splat64(360u64 as u64)), v150, splat(0u32 as u32));
						v178 = add64(v145, splat64(364u64 as u64));
						v180 = lda_u32(add64(v98, splat64(8u64 as u64)), v150);
						v182 = ceq_r(v180, splat(1u32 as u32));
						v183 = bic_r(v150, v182);
						sta_u32(v178, v150, bsl_r(v183, splat(1u32 as u32), splat(0u32 as u32)));
						sta_u32(add64(v145, splat64(368u64 as u64)), v150, splat(0u32 as u32));
						sta_u32(add64(v145, splat64(372u64 as u64)), v150, splat(0u32 as u32));
						(v225, v226) = (v150, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v227 = any(&v225);
								if v227 {
									v233 = clt_r(v226, splat(16u32 as u32));
									v234 = and_r(v225, v233);
									v235 = any(&v234);
									if v235 {
										sta_u32(add64(v145, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v226)), R([vdupq_n_u32(0); 2]))), v234, splat(0u32 as u32));
										v243 = bic_r(v234, v139);
										v244 = any(&v243);
										if v244 {
											v248 = bsl_r(v243, add_r(v226, splat(1u32 as u32)), v226);
											(v225, v226) = (v243, v248);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v229 = bic_r(v150, v139);
							v230 = any(&v229);
							if v230 {
								v251 = 0u32;
								'l29: loop {
									sta_u32(add64(v145, splat64(((448u32.wrapping_add(4u32.wrapping_mul(v251)) as u64)) as u64)), v229, splat(0u32 as u32));
									if v230 {
										v260 = v251.wrapping_add(1u32);
										if v230 {
											if ((v260 < 8u32)) {
												v251 = v260;
												continue 'l29;
											} else {
												break 'b13;
											}
										} else {
											break 'b13;
										}
									} else {
										break 'b13;
									}
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v193 = lda_u32(add64(v92, splat64(0u64 as u64)), v140);
				v194 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v193);
				v196 = lda_u32(add64(v98, splat64(8u64 as u64)), v140);
				v198 = lda_u32(add64(v92, splat64(4u64 as u64)), v140);
				v199 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v198);
				v201 = lda_u32(add64(v92, splat64(20u64 as u64)), v140);
				v202 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v69, v201);
				v203 = (l64(v194)[first(&v140)] as u64);
				v204 = (l64(v199)[first(&v140)] as u64);
				v205 = (l64(v145)[first(&v140)] as u64);
				v206 = (l64(v202)[first(&v140)] as u64);
				v207 = (words2(v196)[first(&v140)] as u32);
				v208 = i818a5fe43ef51384(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v203, v204, v205, v206, v207);
				v210 = lda_u32(add64(v194, splat64(496u64 as u64)), v140);
				v211 = add_r(splat(4u32 as u32), v210);
				v215 = cat_w(add_r(splat(384u32 as u32), mul_r(mul_r(splat(4u32 as u32), v211), splat(v208 as u32))), R([vdupq_n_u32(0); 2]));
				v216 = (l64(v108)[first(&v140)] as u64);
				v217 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v140, v216, 2u32, v215);
				v219 = ceq_r(v217, R([vdupq_n_u32(0); 2]));
				v220 = and_r(v140, v219);
				v221 = orr_r(v139, v220);
				v222 = bic_r(v140, v221);
				v223 = any(&v222);
				if v223 {
					v268 = (l64(v108)[first(&v222)] as u64);
					v269 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v268, 4u32, 384u64);
					if ((!v269)) {
						return ;
					} else {
						if v223 {
							v276 = lda_u32(add64(v92, splat64(8u64 as u64)), v222);
							v277 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v69, v276);
							v279 = lda_u32(add64(v92, splat64(16u64 as u64)), v222);
							v280 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v222, v69, v279);
							sta_u32(add64(v277, splat64(320u64 as u64)), v222, splat(v208 as u32));
							sta_u32(add64(v277, splat64(324u64 as u64)), v222, v211);
							sta_u32(add64(v280, splat64(320u64 as u64)), v222, splat(0u32 as u32));
							sta_u32(add64(v280, splat64(324u64 as u64)), v222, v211);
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
	} else {
		i938c052acdceb35a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v19, a0, a1, a2, v63, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_counts`, called.
pub(super) unsafe fn if3f7b09633e15388(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32(add64(a2, splat64(324u64 as u64)), v34);
					v49 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v42, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v34);
					v50 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v49, splat(a4 as u32));
					v54 = lda_u32(add64(a0, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
					v58 = bsl_r(v34, ceq_r(cne_r(and_r(v54, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v32);
					v61 = v58;
					break 'b6;
				} else {
					v61 = v32;
					break 'b6;
				}
			}
			v62 = v61;
			v63 = and_r(v1, v62);
			v64 = bic_r(v1, v63);
			v65 = any(&v64);
			if v65 {
				v73 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v31), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v64);
				v74 = bsl_r(v64, v73, splat(4294967295u32 as u32));
				v39 = v74;
				break 'b5;
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = i7429d79168640a6e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_own_set_chain`, called.
pub(super) unsafe fn if429e4d9153f9b46(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32(add64(a0, splat64(200u64 as u64)), v3);
				v33 = lda_u32(add64(v29, splat64(324u64 as u64)), v3);
				v40 = lda_u32(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, v31), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v3);
				v43 = lda_u64(v41, v3);
				v44 = lda_u64(v41, v3);
				v46 = lda_u32(add64(v44, splat64(488u64 as u64)), v3);
				v51 = lda_u32(add64(v44, cat_w(add_r(v46, mul_r(splat(4u32 as u32), v40)), R([vdupq_n_u32(0); 2]))), v3);
				v55 = lda_u32(add64(v43, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v56 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v42, v40, v55);
				v57 = lda_u64(v41, v3);
				v60 = lda_u32(add64(v57, cat_w(v56, R([vdupq_n_u32(0); 2]))), v3);
				v61 = cne_r(v60, splat(6u32 as u32));
				v62 = v61;
				v63 = bic_r(v3, v62);
				v64 = any(&v63);
				if v64 {
					v70 = lda_u64(v41, v63);
					v74 = lda_u32(add64(v70, cat_w(add_r(v56, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v63);
					v77 = bsl_r(v63, cne_r(and_r(v74, splat(16777216u32 as u32)), splat(0u32 as u32)), v61);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v61;
					break 'b6;
				}
			}
			v81 = v80;
			v82 = and_r(v3, v81);
			v83 = bic_r(v3, v82);
			v84 = any(&v83);
			if v84 {
				'b11: {
					v86 = add64(a0, splat64(184u64 as u64));
					v87 = lda_u64(v86, v83);
					v88 = lda_u64(v41, v83);
					v92 = lda_u32(add64(v88, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v93 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, v87, v92);
					v95 = ceq_r(v93, splat(4294967295u32 as u32));
					v96 = bic_r(v83, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(v86, v96);
						v102 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v96, v100, add64(a0, splat64(208u64 as u64)), v93);
						v103 = bsl_r(v96, v102, splat(4294967295u32 as u32));
						v106 = v103;
						break 'b11;
					} else {
						v106 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v107 = cne_r(v106, splat(4294967295u32 as u32));
					v108 = v107;
					v109 = and_r(v83, v108);
					v110 = any(&v109);
					if v110 {
						v112 = lda_u64(v86, v109);
						v114 = lda_u32(add64(a0, splat64(236u64 as u64)), v109);
						v116 = add_r(mul_r(v114, splat(8u32 as u32)), v106);
						v118 = lda_u32(add64(v112, splat64(324u64 as u64)), v109);
						v124 = lda_u32(add64(v112, cat_w(add_r(add_r(v118, mul_r(splat(128u32 as u32), v116)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
						v126 = bsl_r(v109, cne_r(v124, splat(0u32 as u32)), v107);
						v129 = v126;
						break 'b14;
					} else {
						v129 = v107;
						break 'b14;
					}
				}
				v130 = bsl_r(v83, v129, splat(if false { u32::MAX } else { 0 }));
				v68 = v130;
				break 'b5;
			} else {
				v68 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v66 = ie4cfad0f014ab1c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v21);
			v68 = splat(if v66 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v68;
}

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe fn if46a6a5ff8c500e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i88dbc090ae4a7787(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `src_get`, called.
pub(super) unsafe fn if46f420efeb2f196(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v31: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v31 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7936, 80);
				v17 = fla(cx.fp as u64 + 7424, 4);
				v18 = fla(cx.fp as u64 + 7680, 1);
				v19 = fla(cx.fp as u64 + 10496, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					i3514431a7d192d82(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), a1, v17, v18);
					v34 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				} else {
					i9d0930b9f4402bb1(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 30208, 80);
					cpy(at((cx.fp as u64 + 10496), iota(0), 80), at((cx.fp as u64 + 30208), iota(0), 80), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7936), iota(0), 80), at((cx.fp as u64 + 10496), iota(0), 80), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(4 * r))));
					v49 = i56305ae3d8661d5b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v6 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 7424)) as *const u32).add(4 * r))));
				v56 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v45, v16, v55, a2);
				v57 = bsl_w(v45, v56, v52);
				v31 = v57;
				break 'b3;
			} else {
				v31 = v52;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `merge_ranges_items_n`, called.
pub(super) unsafe fn if4741a701e8c1f00(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v59: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
					v33 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v13, a1, a2, false);
					v37 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v2)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v2, v50);
				v52 = any(&v51);
				if v52 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v44, v46);
					v55 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v48, v46);
					v59 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v67 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = fla(cx.fp as u64 + 39936, 216);
					cpy(at((cx.fp as u64 + 39936), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v72, 216);
					v77 = fla(cx.fp as u64 + 40120, 216);
					v78 = ld_u64(((cx.fp as u64 + 40120)) as *const u8, iota(0), 216);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v72);
					v81 = add_r(v80, splat(8u32 as u32));
					v82 = fla(cx.fp as u64 + 25600, 216);
					v83 = (l64(v24)[first(&v72)] as u64);
					v85 = eq64(v24, splat64(v83 as u64));
					v86 = bic_r(v72, v85);
					v87 = any(&v86);
					if v87 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v91 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v83);
						v95 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v98 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v99 = fla(cx.fp as u64 + 32512, 216);
					if v87 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v102 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v83);
						v106 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v110 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v72, 64);
				v113 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v72);
				v116 = mul_r(v111, v115);
				v118 = cgt_r(v81, v116);
				v119 = bic_r(v72, v118);
				v121 = bsl_r(v72, bsl_r(v119, v116, v81), splat(0u32 as u32));
				v30 = v121;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = if55c3cebd26d98c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `layer_reading`, called.
pub(super) unsafe fn if4e29412a0aa3850(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u64;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v4 = (((a0 as u64)) as *const u64).read_unaligned();
		v5 = fla(cx.fp as u64 + 3072, 4);
		v6 = fla(cx.fp as u64 + 3328, 4);
		v7 = i9a33779bafd891d1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, splat64(a0 as u64), a1, v5, v6);
		v8 = v7;
		v9 = and_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 3072)) as *const u32).add(4 * r))));
			v13 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 3328)) as *const u32).add(4 * r))));
			v14 = idb69e6c10c38497a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, v4, v12, v13, a2);
			v15 = bsl_r(v9, v14, v7);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v7;
			break 'b3;
		}
	}
	return v18;
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn if4ec2f7f083a01b2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v35: R<4>;
	let mut v43: bool;
	let mut v37: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v45: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v69: R<2>;
	'b4: {
		v2 = k;
		v10 = 0u32;
		v16 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v17 = add_r(v16, splat(4u32 as u32));
		v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v17), 1);
		v21 = add_r(v16, splat(8u32 as u32));
		v22 = add_r(v21, splat(0u32 as u32));
		v25 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v22), 1);
		v27 = i3dc4bf249ec847a8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v25);
		v29 = cgt_r(v20, splat(1u32 as u32));
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			(v39, v40, v41, v42) = (v30, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v39);
					if v43 {
						v51 = clt_r(v40, v20);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							v56 = add_r(v21, v40);
							v59 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v56), 1);
							v61 = bsl_r(v52, v59, v42);
							v62 = i3dc4bf249ec847a8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, a3, v61);
							v64 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, 0u64, 0u32, v41, v62);
							v65 = bsl_w(v52, v64, v41);
							if v53 {
								v69 = bsl_r(v52, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42) = (v52, v69, v65, v61);
								continue 'l3;
							} else {
								v45 = v65;
								break 'b9;
							}
						} else {
							v45 = v41;
							break 'b9;
						}
					} else {
						v45 = v41;
						break 'b9;
					}
				}
				v46 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v30, 0u64, 0u32, v45, 24301u64);
				v48 = bsl_w(v30, v46, v27);
				v35 = v48;
				break 'b4;
			}
		} else {
			v35 = v27;
			break 'b4;
		}
	}
	v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v35);
	return v37;
}

