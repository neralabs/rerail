//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i6f49ba7384eedac5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<4>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<4>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u16;
	let mut v116: u16;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v148: u64;
	let mut v150: R<4>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v162: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v175: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v618: bool;
	let mut v621: bool;
	let mut v167: u32;
	let mut v188: u32;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v195: R<8>;
	let mut v196: R<4>;
	let mut v199: R<4>;
	let mut v168: u32;
	let mut v201: R<4>;
	let mut v205: R<4>;
	let mut v203: bool;
	let mut v623: R<4>;
	let mut v626: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: u16;
	let mut v209: i32;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: u32;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: R<4>;
	let mut v235: R<4>;
	let mut v627: R<4>;
	let mut v628: bool;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v240: R<4>;
	let mut v630: R<4>;
	let mut v269: R<4>;
	let mut v262: u16;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v267: R<4>;
	let mut v250: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v258: R<4>;
	let mut v259: bool;
	let mut v279: bool;
	let mut v275: R<4>;
	let mut v276: u32;
	let mut v277: bool;
	let mut v505: R<4>;
	let mut v506: u32;
	let mut v507: u32;
	let mut v508: R<4>;
	let mut v509: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v518: u32;
	let mut v281: u32;
	let mut v282: u64;
	let mut v284: u64;
	let mut v285: i32;
	let mut v287: i32;
	let mut v290: bool;
	let mut v522: i32;
	let mut v523: u32;
	let mut v529: R<4>;
	let mut v530: u32;
	let mut v526: R<4>;
	let mut v527: bool;
	let mut v519: u32;
	let mut v390: R<8>;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v401: bool;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v538: bool;
	let mut v540: R<4>;
	let mut v541: u32;
	let mut v543: R<4>;
	let mut v546: R<4>;
	let mut v584: bool;
	let mut v292: R<4>;
	let mut v299: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v312: u64;
	let mut v314: u32;
	let mut v316: u32;
	let mut v317: bool;
	let mut v406: R<8>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v412: R<8>;
	let mut v414: R<4>;
	let mut v416: R<4>;
	let mut v419: R<8>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v428: R<4>;
	let mut v429: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v438: R<4>;
	let mut v442: R<4>;
	let mut v445: R<4>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v450: R<4>;
	let mut v451: bool;
	let mut v553: R<4>;
	let mut v554: R<4>;
	let mut v555: R<4>;
	let mut v557: R<4>;
	let mut v560: R<8>;
	let mut v566: R<8>;
	let mut v567: R<8>;
	let mut v568: R<4>;
	let mut v572: R<4>;
	let mut v574: R<8>;
	let mut v575: R<4>;
	let mut v579: R<4>;
	let mut v548: R<4>;
	let mut v549: R<4>;
	let mut v586: R<4>;
	let mut v589: R<4>;
	let mut v320: u32;
	let mut v324: u64;
	let mut v327: u64;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: bool;
	let mut v461: R<4>;
	let mut v590: R<4>;
	let mut v591: bool;
	let mut v328: bool;
	let mut v470: R<4>;
	let mut v474: R<8>;
	let mut v476: R<4>;
	let mut v477: R<4>;
	let mut v478: R<4>;
	let mut v479: R<4>;
	let mut v484: R<4>;
	let mut v491: R<4>;
	let mut v494: R<4>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v467: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v346: R<4>;
	let mut v351: R<4>;
	let mut v498: R<4>;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v610: u64;
	let mut v614: R<4>;
	let mut v356: R<4>;
	let mut v359: R<4>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v365: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v376: R<4>;
	let mut v383: R<4>;
	let mut v386: R<4>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 4]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v44 = (((v3 as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v51 = (v19 != 0);
		if v51 {
			v53 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v57 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v53 >= v57)) {
				return;
			} else {
				v62 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v67 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v62 >= v67)) {
					return;
				} else {
					v71 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v76 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v71 >= v76)) {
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
	'b12: {
		v81 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v51 {
			v86 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v88 = v86.wrapping_mul(v87);
			v92 = v88;
			break 'b12;
		} else {
			v90 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v92 = v90;
			break 'b12;
		}
	}
	v93 = iota(cx.lid0);
	v94 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v94 >= v44)) {
		return;
	} else {
		v98 = (v94 as u64);
		v99 = v98.wrapping_mul(28u64);
		v100 = v5.wrapping_add(v99);
		v102 = (((v100.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v102 != 0u32)) {
			return;
		} else {
			v107 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v107 == 0u32)) {
				return;
			} else {
				'b22: {
					v111 = v4.wrapping_add(v99);
					v112 = (((v100 as u64)) as *const u32).read_unaligned();
					v114 = (v112.wrapping_sub(1u32) as u16);
					v116 = (((v111.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
					v117 = (v116 as u32);
					v119 = v46.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
					v123 = v6.wrapping_add((((v94.wrapping_mul(v46) as u64)).wrapping_mul(2u64)));
					v127 = v7.wrapping_add((((v94.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
					v129 = v8.wrapping_add(v98.wrapping_mul(4u64));
					v133 = v9.wrapping_add((((v94.wrapping_mul(v119) as u64)).wrapping_mul(16u64)));
					v135 = (v94.wrapping_mul(v48) as u64);
					v136 = v10.wrapping_add(v135);
					v138 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
					v143 = v13.wrapping_add(v135.wrapping_mul(8u64));
					v148 = v18.wrapping_add((((v117.wrapping_mul(v46).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
					v150 = { let mut _a = [0u32; 4]; vst1q_u32(_a.as_mut_ptr(), ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v81.0[r], vdupq_n_s32(-4)); r += 1; } R(_o) }).0[0]); splat(_a[0]) };
					v151 = v92.checked_div(16u32).unwrap_or(0);
					v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
					v154 = (words4(v150)[first(&v2) & 15] as u32);
					if ((v154 < v153)) {
						(v157, v158) = (v154, 0u32);
						'l21: loop {
							'b31: {
								'b29: {
									v159 = (v114 as u32);
									v160 = (v159 != 0u32);
									if v160 {
										v175 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((((v175.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
											v167 = v158;
											break 'b31;
										} else {
											(v184, v185, v186) = (0u32, 0u32, v158);
											break 'b29;
										}
									} else {
										(v184, v185, v186) = (0u32, 0u32, v158);
										break 'b29;
									}
								}
								'l29: loop {
									'b38: {
										v188 = v157.wrapping_mul(32u32).wrapping_add(v184);
										v189 = add_r(splat(v188 as u32), v93);
										v190 = clt_r(v189, splat(v46 as u32));
										v191 = v190;
										v192 = bic_r(v2, v191);
										v195 = add64(splat64(v123 as u64), mul64(cat_w(v189, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64)));
										v196 = ld_i16(base_on(&v191, 0u64.wrapping_add((v123 as u64))), ix_on(v191, v189), 2);
										v199 = and_r(bsl_r(v192, splat(0u32 as u32), v196), splat(0xffff));
										if v160 {
											v201 = v199;
											v205 = v201;
											break 'b38;
										} else {
											'b44: {
												v203 = any(&v191);
												if v203 {
													v216 = mul_r(splat(2u32 as u32), v189);
													v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v191, v216), 4);
													v221 = v220;
													v222 = and_r(v221, splat((2147483647i64 as i32) as u32));
													v223 = add_r(v216, splat(1u32 as u32));
													v227 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v191, v223), 4);
													v228 = v227;
													v232 = bsl_r(v191, ceq_r(orr_r(v222, and_r(v228, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v190);
													v235 = v232;
													break 'b44;
												} else {
													v235 = v190;
													break 'b44;
												}
											}
											v236 = v235;
											v237 = bic_r(v2, v236);
											v240 = bsl_r(v237, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
											v205 = v240;
											break 'b38;
										}
									}
									'b49: {
										v206 = and_r(v205, splat(0xffff));
										v207 = v206;
										v208 = ((-1i64 as i32) as u16);
										v209 = (v208 as i32);
										v211 = and_r(v190, cne_r(v207, splat(v209 as u32)));
										v212 = v211;
										v213 = bits(&v212) as u32;
										if ((v213 != 0u32)) {
											'b50: {
												v245 = ((((v213 & 0u32.wrapping_sub(v213))).wrapping_sub(1u32)).count_ones() as u32);
												v246 = (v159 == 0u32);
												if v246 {
													v269 = splat(0u32 as u32);
													break 'b50;
												} else {
													v262 = (v245 as u16);
													v263 = v206;
													v265 = { let v = words4(v263); let l = words4(splat(((v262 as u32)) as u32)); let b = bits(&v2); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
													v267 = v265;
													v269 = v267;
													break 'b50;
												}
											}
											'b56: {
												if v246 {
													v279 = v246;
													break 'b56;
												} else {
													v275 = and_r(v211, cne_r(v206, v269));
													v276 = bits(&v275) as u32;
													v277 = (v276 == 0u32);
													v279 = v277;
													break 'b56;
												}
											}
											if v279 {
												'b73: {
													v281 = (words4(v269)[first(&v2) & 15] as u32);
													v282 = (v281 as u64);
													v284 = v143.wrapping_add(v282.wrapping_mul(8u64));
													v285 = (((v284 as u64)) as *const i32).read_unaligned();
													v287 = (((v284.wrapping_add(4u64) as u64)) as *const i32).read_unaligned();
													if ((v285 == (-1i64 as i32))) {
														break 'b73;
													} else {
														if ((v287 == (-1i64 as i32))) {
															break 'b73;
														} else {
															'b88: {
																v299 = v141.wrapping_add(v282.wrapping_mul(40u64));
																v301 = (((v299.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																v302 = (v301 & 65535u32);
																v303 = v301.wrapping_shr(16u32 as u32);
																v305 = ((v302 as u64)).wrapping_mul(4u64);
																v307 = (((v17.wrapping_add(v305) as u64)) as *const u32).read_unaligned();
																v309 = (((v15.wrapping_add(v305) as u64)) as *const u32).read_unaligned();
																v312 = v14.wrapping_add((((v309 as u64)).wrapping_mul(4u64)));
																v314 = (((v16.wrapping_add(v305) as u64)) as *const u32).read_unaligned();
																v316 = 1u32.wrapping_shl(v314 as u32).wrapping_sub(1u32);
																v317 = (v307 == 2u32);
																if v317 {
																	v320 = (((v299.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v324 = v12.wrapping_add((((v320.wrapping_mul(16u32) as u64)).wrapping_mul(4u64)));
																	v327 = v324;
																	break 'b88;
																} else {
																	v327 = v12;
																	break 'b88;
																}
															}
															v328 = any(&v212);
															if v328 {
																'b101: {
																	v330 = mul_r(splat(v314 as u32), v189);
																	v331 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v330.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																	v332 = and_r(v330, splat(31u32 as u32));
																	v336 = ld_u32((0u64.wrapping_add((v312 as u64))) as *const u8, ix_on(v212, v331), 4);
																	v337 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v336.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v332.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
																	v340 = cgt_r(add_r(v332, splat(v314 as u32)), splat(32u32 as u32));
																	v341 = and_r(v212, v340);
																	v342 = add_r(v331, splat(1u32 as u32));
																	v346 = ld_u32(base_on(&v341, 0u64.wrapping_add((v312 as u64))), ix_on(v341, v342), 4);
																	v351 = and_r(bsl_r(v341, orr_r(v337, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v346.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v332).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v337), splat(v316 as u32));
																	if ((v307 == 1u32)) {
																		v356 = and_r(cge_r(v351, splat(v303 as u32)), splat(1));
																		v359 = v356;
																		break 'b101;
																	} else {
																		if v317 {
																			v368 = and_r(v351, splat(0xffff));
																			v369 = clt_r(v368, splat(512u32 as u32));
																			v370 = v369;
																			v371 = and_r(v212, v370);
																			v372 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v368.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																			v376 = ld_u32(base_on(&v371, 0u64.wrapping_add((v327 as u64))), ix_on(v371, v372), 4);
																			v383 = and_r(ceq_r(and_r(v369, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v376.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v368, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 4])), splat(1));
																			v359 = v383;
																			break 'b101;
																		} else {
																			v386 = and_r(cne_r(v351, splat(v303 as u32)), splat(1));
																			v359 = v386;
																			break 'b101;
																		}
																	}
																}
																v361 = cne_r(v359, R([vdupq_n_u32(0); 4]));
																v362 = bic_r(v212, v361);
																v365 = bsl_r(v212, and_r(bsl_r(v362, splat(v285 as u32), splat(v287 as u32)), splat(0xffff)), v206);
																v249 = v365;
																break 'b49;
															} else {
																v249 = v206;
																break 'b49;
															}
														}
													}
												}
												v292 = bsl_r(v212, splat(v208 as u32), v206);
												v249 = v292;
												break 'b49;
											} else {
												v290 = any(&v212);
												if v290 {
													v390 = add64(splat64(v143 as u64), mul64(cat_w(v206, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64)));
													v391 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v212, v206), 8);
													v393 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v212, v206), 8);
													v394 = ceq_r(v391, splat((-1i64 as i32) as u32));
													v397 = orr_r(v394, ceq_r(v393, splat((-1i64 as i32) as u32)));
													v398 = and_r(v212, v397);
													v399 = bic_r(v212, v397);
													v400 = bsl_r(v398, splat(v208 as u32), v206);
													v401 = any(&v399);
													if v401 {
														'b91: {
															v406 = add64(splat64(v141 as u64), mul64(cat_w(v400, R([vdupq_n_u32(0); 4])), splat64(40u64 as u64)));
															v408 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v399, v400), 40);
															v409 = and_r(v408, splat(65535u32 as u32));
															v410 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v408.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v412 = mul64(cat_w(v409, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
															v414 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v399, v409), 4);
															v416 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v399, v409), 4);
															v419 = add64(splat64(v14 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
															v421 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v399, v409), 4);
															v422 = mul_r(v421, v189);
															v423 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v422.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v424 = and_r(v422, splat(31u32 as u32));
															v428 = lda_u32(add64(v419, mul64(cat_w(v423, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v399);
															v429 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v428.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v424.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
															v432 = cgt_r(add_r(v424, v421), splat(32u32 as u32));
															v433 = and_r(v399, v432);
															v438 = lda_u32(add64(v419, mul64(cat_w(add_r(v423, splat(1u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v433);
															v442 = bsl_r(v433, orr_r(v429, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v438.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v424).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v429);
															v445 = and_r(v442, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v421.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)));
															v447 = ceq_r(v414, splat(1u32 as u32));
															v448 = bic_r(v399, v447);
															v450 = and_r(cge_r(v445, v410), splat(1));
															v451 = any(&v448);
															if v451 {
																'b96: {
																	v455 = ceq_r(v414, splat(2u32 as u32));
																	v456 = and_r(v448, v455);
																	v457 = bic_r(v448, v455);
																	v458 = any(&v456);
																	if v458 {
																		v470 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v456, v400), 40);
																		v474 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v470, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v476 = and_r(v445, splat(0xffff));
																		v477 = clt_r(v476, splat(512u32 as u32));
																		v478 = v477;
																		v479 = and_r(v456, v478);
																		v484 = lda_u32(add64(v474, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v476.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v479);
																		v491 = and_r(ceq_r(and_r(v477, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v484.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v476, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 4])), splat(1));
																		v494 = v491;
																		break 'b96;
																	} else {
																		v494 = splat(v38 as u32);
																		break 'b96;
																	}
																}
																v498 = bsl_r(v448, bsl_r(v457, and_r(cne_r(v445, v410), splat(1)), v494), v450);
																v461 = v498;
																break 'b91;
															} else {
																v461 = v450;
																break 'b91;
															}
														}
														v463 = cne_r(v461, R([vdupq_n_u32(0); 4]));
														v464 = bic_r(v399, v463);
														v467 = bsl_r(v399, and_r(bsl_r(v464, v391, v393), splat(0xffff)), v400);
														v249 = v467;
														break 'b49;
													} else {
														v249 = v400;
														break 'b49;
													}
												} else {
													v249 = v206;
													break 'b49;
												}
											}
										} else {
											v249 = v206;
											break 'b49;
										}
									}
									'b55: {
										v250 = v249;
										v252 = and_r(v190, cne_r(v250, v207));
										v253 = cne_r(v250, splat(v209 as u32));
										v254 = and_r(v252, v253);
										v258 = and_r(v190, cne_r(v250, v199));
										v259 = any(&v258);
										if v259 {
											stj_u16(v258, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v249.0[r])))); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v188 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b63: {
										v505 = and_r(v190, v253);
										v506 = bits(&v505) as u32;
										v507 = (v185 | v506);
										v508 = v254;
										v509 = bits(&v508) as u32;
										v510 = (v509.count_ones() as u32);
										v512 = (((v510 as u16)) as u32);
										if ((v512 != 0u32)) {
											'b68: {
												if ((v151 == 1u32)) {
													v522 = (v186 as i32);
													v523 = v186.wrapping_add(v512);
													(v529, v530) = (splat(v522 as u32), v523);
													break 'b68;
												} else {
													'b80: {
														v526 = ceq_r(v93, splat(0u32 as u32));
														v527 = any(&v526);
														if v527 {
															v540 = { let b = bits(&v526); let x = (v512 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
															v541 = (words4(v540)[first(&v526) & 15] as u32);
															v543 = bsl_r(v526, splat(((v541 as i32)) as u32), splat((0i64 as i32) as u32));
															v546 = v543;
															break 'b80;
														} else {
															v546 = splat((0i64 as i32) as u32);
															break 'b80;
														}
													}
													v548 = { let mut _a = [0u32; 4]; vst1q_u32(_a.as_mut_ptr(), v546.0[0]); splat(_a[0]) };
													v549 = v548;
													(v529, v530) = (v549, v186);
													break 'b68;
												}
											}
											v536 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v509 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
											v537 = v536;
											v538 = any(&v508);
											if v538 {
												v553 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v508, v249), 1);
												v554 = v553;
												v555 = v529;
												v557 = add_r(v555, v537);
												v560 = add64(splat64(v133 as u64), mul64(cat_w(v557, R([vdupq_n_u32(0); 4])), splat64(16u64 as u64)));
												{ let i = words4(v557); stj_u32(v508, v189, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												{ let i = words4(v557); stj_u16(v508, v249, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												{ let i = words4(v557); stj_u16(v508, v554, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v566 = add64(v560, splat64(8u64 as u64));
												v567 = add64(v566, splat64(0u64 as u64));
												v568 = mul_r(splat(2u32 as u32), v189);
												v572 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v508, v568), 4);
												{ let i = words4(v557); stj_u32(v508, v572, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v574 = add64(v566, splat64(4u64 as u64));
												v575 = add_r(v568, splat(1u32 as u32));
												v579 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v508, v575), 4);
												{ let i = words4(v557); stj_u32(v508, v579, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v518 = v530;
												break 'b63;
											} else {
												v518 = v530;
												break 'b63;
											}
										} else {
											v518 = v186;
											break 'b63;
										}
									}
									v519 = v184.wrapping_add(16u32);
									if ((v519 < 32u32)) {
										(v184, v185, v186) = (v519, v507, v518);
										continue 'l29;
									} else {
										'b87: {
											v584 = (v507 == 0u32);
											if v584 {
												v586 = ceq_r(v93, splat(0u32 as u32));
												v589 = v586;
												break 'b87;
											} else {
												v589 = splat(if v584 { u32::MAX } else { 0 });
												break 'b87;
											}
										}
										v590 = v589;
										v591 = any(&v590);
										if v591 {
											if ((v151 == 1u32)) {
												v599 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
												v602 = (!1u32.wrapping_shl(((v157 & 31u32)) as u32));
												v603 = (((v599 as u64)) as *const u32).read_unaligned();
												(((v599 as u64)) as *mut u32).write_unaligned(((v603 & v602)));
												v167 = v518;
												break 'b31;
											} else {
												v610 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
												{ let b = bits(&v590); let xs = words4(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v610 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
												v167 = v518;
												break 'b31;
											}
										} else {
											v167 = v518;
											break 'b31;
										}
									}
								}
							}
							v168 = v157.wrapping_add(v151);
							if ((v168 < v153)) {
								(v157, v158) = (v168, v167);
								continue 'l21;
							} else {
								v162 = v167;
								break 'b22;
							}
						}
					} else {
						v162 = 0u32;
						break 'b22;
					}
				}
				'b30: {
					v163 = (v151 == 1u32);
					if v163 {
						v618 = (v162 != 0u32);
						v621 = v618;
						break 'b30;
					} else {
						v621 = v163;
						break 'b30;
					}
				}
				'b41: {
					if v621 {
						v623 = ceq_r(v93, splat(0u32 as u32));
						v626 = v623;
						break 'b41;
					} else {
						v626 = splat(if v621 { u32::MAX } else { 0 });
						break 'b41;
					}
				}
				v627 = v626;
				v628 = any(&v627);
				if v628 {
					{ let b = bits(&v627); if b != 0 { let x = (v162 as u32); let _ = AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					return;
				} else {
					return;
				}
			}
		}
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i740e1e284206461a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<8>;
	let mut v53: R<4>;
	let mut v54: R<8>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 4]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v44), 4);
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = ld_u32((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v47, v58), 4);
		stj_u32(v47, v62, |j| ((0u64.wrapping_add((v5 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
		return;
	} else {
		return;
	}
}

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i77b3dde741a12d51(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v13: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v641: R<4>;
	let mut v642: bool;
	let mut v644: R<4>;
	let mut v649: R<4>;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v658: u32;
	let mut v659: R<4>;
	let mut v660: R<4>;
	let mut v678: R<4>;
	let mut v683: R<4>;
	let mut v663: R<4>;
	let mut v667: R<4>;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v673: R<4>;
	let mut v674: R<4>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 4]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(576) as *const u32).read_unaligned();
	v105 = (st.add(592) as *const u32).read_unaligned();
	v107 = (st.add(608) as *const R<4>).read_unaligned();
	v108 = (st.add(672) as *const R<4>).read_unaligned();
	v116 = (st.add(736) as *const R<4>).read_unaligned();
	v117 = (st.add(800) as *const R<4>).read_unaligned();
	v118 = (st.add(864) as *const R<4>).read_unaligned();
	v119 = (st.add(928) as *const bool).read_unaligned();
	v125 = (st.add(944) as *const R<4>).read_unaligned();
	v126 = (st.add(1008) as *const R<4>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v644); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let i = words4(v649); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v641 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v642 = any(&v641);
		if v642 {
			'b11: {
				if v642 {
					if ((0u32 < v66)) {
						(v658, v659, v660) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v663 = mul_r(splat(2u32 as u32), add_r(splat(v658.wrapping_mul(v105) as u32), v107));
							v667 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v641, v663), 4);
							v668 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v659.0[r], v667.0[r]); r += 1; } R(_o) };
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v641, v669), 4);
							v674 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v660.0[r], v673.0[r]); r += 1; } R(_o) };
							if v642 {
								v694 = v658.wrapping_add(1u32);
								if v642 {
									if ((v694 < v66)) {
										(v658, v659, v660) = (v694, v668, v674);
										continue 'l12;
									} else {
										(v676, v677) = (v668, v674);
										break 'b11;
									}
								} else {
									(v676, v677) = (v668, v674);
									break 'b11;
								}
							} else {
								(v676, v677) = (v668, v674);
								break 'b11;
							}
						}
					} else {
						(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v678 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v678); stj_u32(v641, v676, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let i = words4(v683); stj_u32(v641, v677, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
pub(super) unsafe fn i79a119416adeeb0f(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<4>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<8>;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: bool;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v162: R<8>;
	let mut v164: R<8>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: bool;
	let mut v171: R<8>;
	let mut v174: R<4>;
	let mut v178: R<8>;
	let mut v182: R<8>;
	let mut v185: R<8>;
	let mut v187: R<8>;
	let mut v189: R<8>;
	let mut v194: R<8>;
	let mut v192: R<8>;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v198: R<8>;
	let mut v201: R<4>;
	let mut v205: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v213: R<4>;
	let mut v214: R<8>;
	let mut v221: R<8>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v235: R<4>;
	let mut v249: R<4>;
	let mut v255: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v242: R<4>;
	let mut v244: f32;
	let mut v256: R<4>;
	let mut v259: R<8>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v266: R<8>;
	let mut v270: R<4>;
	'b5: {
		v7 = k;
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
	'b12: {
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b31: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 4])));
					v144 = lo::<4, 8>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<4, 8>(sub64(v142, cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						'b32: {
							v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
							v158 = sub_r(splat(v93 as u32), v157);
							v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
							v164 = shrv64(v162, and_r(lo::<4, 8>(cat_w(v148, R([vdupq_n_u32(0); 4]))), splat(63)));
							v166 = cgt_r(v158, splat(0u32 as u32));
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								v174 = add_r(v144, splat(1u32 as u32));
								v178 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v167, v174), 8);
								v182 = bsl_w(v167, orr_r(v164, shlv64(v178, and_r(lo::<4, 8>(cat_w(v157, R([vdupq_n_u32(0); 4]))), splat(63)))), v164);
								v185 = v182;
								break 'b32;
							} else {
								v185 = v164;
								break 'b32;
							}
						}
						v187 = bsl_w(v152, and_r(v185, splat64(v102 as u64)), splat64(0u64 as u64));
						v171 = v187;
						break 'b31;
					} else {
						v171 = splat64(0u64 as u64);
						break 'b31;
					}
				}
				'b35: {
					if ((v103 == 0u32)) {
						v189 = cat_w(v125, R([vdupq_n_u32(0); 4]));
						v194 = v189;
						break 'b35;
					} else {
						v192 = and_r(v171, splat64(((v111 as u64)) as u64));
						v194 = v192;
						break 'b35;
					}
				}
				'b38: {
					v196 = bsl_r(v136, (lo::<4, 8>(v194)), v126);
					v197 = (v38 as u64);
					v198 = shr64(v171, (v197 as u32) % 64);
					v201 = lo::<4, 8>(and_r(v198, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v205 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmulq_f32_bits(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcvtq_f32_u32_bits(v201.0[r]); r += 1; } R(_o) }).0[r], splat(v44.to_bits()).0[r]); r += 1; } R(_o) };
						v209 = v205;
						break 'b38;
					} else {
						if ((v42 == (2i64 as i32))) {
							v235 = v201;
							v209 = v235;
							break 'b38;
						} else {
							if ((v42 == (1i64 as i32))) {
								v242 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v136, v201), 4);
								v209 = v242;
								break 'b38;
							} else {
								v244 = f32::from_bits(2139095040u32 as u32);
								v209 = splat(v244.to_bits());
								break 'b38;
							}
						}
					}
				}
				'b45: {
					v210 = bsl_r(v136, v209, v127);
					v213 = bsl_r(v136, ne64(and_r(v171, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v214 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v196; { let o: R<4> = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<4> = bsl_r(v136, v, o); for r in 0..4 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v210; { let o: R<4> = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<4> = bsl_r(v136, v, o); for r in 0..4 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v213, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v221 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v224 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v226 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v228 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 4]));
					v229 = bsl_r(v136, v224, v129);
					v230 = bsl_r(v136, v226, v130);
					v231 = bsl_r(v136, v228, v131);
					if ((v46 != 0u32)) {
						v249 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v136, v229), 4);
						v255 = v249;
						break 'b45;
					} else {
						v251 = v231;
						v252 = bic_r(v136, v251);
						v253 = bsl_r(v252, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v255 = v253;
						break 'b45;
					}
				}
				v256 = mul_r(splat(2u32 as u32), v125);
				v259 = add64(splat64(v12 as u64), mul64(cat_w(v256, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
				v261 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(eor_r(v230, splat(0x8000_0000u32)).0[r], v255.0[r], v230.0[r]); r += 1; } R(_o) };
				{ let i = words4(v256); stj_u32(v136, v261, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v263 = add_r(v256, splat(1u32 as u32));
				v266 = add64(splat64(v12 as u64), mul64(cat_w(v263, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
				{ let i = words4(v263); stj_u32(v136, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmulq_f32_bits(v230.0[r], v255.0[r]); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v137 {
					v270 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v270, v196, v210, v213, v229, v230, v231);
					continue 'l22;
				} else {
					return;
				}
			} else {
				return;
			}
		} else {
			return;
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i79d9999c59e69870(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<4>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v642: R<4>;
	let mut v643: R<4>;
	let mut v644: bool;
	let mut v646: R<4>;
	let mut v651: R<4>;
	let mut v678: R<4>;
	let mut v679: R<4>;
	let mut v660: u32;
	let mut v661: R<4>;
	let mut v662: R<4>;
	let mut v680: R<4>;
	let mut v685: R<4>;
	let mut v665: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v675: R<4>;
	let mut v676: R<4>;
	let mut v696: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<4>).read_unaligned();
	v66 = (st.add(80) as *const u32).read_unaligned();
	v105 = (st.add(96) as *const u32).read_unaligned();
	v107 = (st.add(112) as *const R<4>).read_unaligned();
	v108 = (st.add(176) as *const R<4>).read_unaligned();
	v116 = (st.add(240) as *const R<4>).read_unaligned();
	v117 = (st.add(304) as *const R<4>).read_unaligned();
	v119 = (st.add(368) as *const R<4>).read_unaligned();
	v120 = (st.add(432) as *const bool).read_unaligned();
	v126 = (st.add(448) as *const R<4>).read_unaligned();
	v127 = (st.add(512) as *const R<4>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v646); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let i = words4(v651); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v643, v665), 4);
							v670 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v661.0[r], v669.0[r]); r += 1; } R(_o) };
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v643, v671), 4);
							v676 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v662.0[r], v675.0[r]); r += 1; } R(_o) };
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let i = words4(v680); stj_u32(v643, v678, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let i = words4(v685); stj_u32(v643, v679, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn i7b117d62527c96ef(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i7f100dd64983bfc5(cx, st),
		1 => i94c093e694c73778(cx, st),
		_ => 4294967295,
	}
}

