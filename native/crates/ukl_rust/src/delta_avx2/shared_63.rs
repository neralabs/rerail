//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_order`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib79cdea04cfd49e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v7: R<1>;
	let mut v13: R<1>;
	let mut v28: u64;
	let mut v29: i64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v47: i64;
	let mut v50: i32;
	let mut v60: i64;
	let mut v63: i32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: u32;
	let mut v72: u32;
	let mut v92: i64;
	let mut v93: i64;
	let mut v94: bool;
	let mut v97: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v82: u32;
	let mut v86: u32;
	let mut v177: u32;
	let mut v318: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v101: bool;
	let mut v128: i64;
	let mut v129: i64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v184: u64;
	let mut v185: u32;
	let mut v192: u64;
	let mut v328: R<1>;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v343: bool;
	let mut v108: i64;
	let mut v109: i64;
	let mut v110: bool;
	let mut v113: bool;
	let mut v186: i64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v195: i64;
	let mut v198: i32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v117: u32;
	let mut v121: u32;
	let mut v209: u32;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v228: R<1>;
	let mut v357: u32;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v118: u32;
	let mut v119: bool;
	let mut v224: u8;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v137: bool;
	let mut v153: u32;
	let mut v156: u32;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v261: R<1>;
	let mut v369: R<1>;
	let mut v144: i64;
	let mut v145: i64;
	let mut v146: bool;
	let mut v149: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v269: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v249: u32;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v287: R<1>;
	let mut v292: bool;
	let mut v170: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	'b5: {
		v7 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (a1 as i64);
		v33 = (v29.wrapping_sub(((v28 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v34 = v33.wrapping_add(40u32);
		v38 = (((v28.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v33.wrapping_add(56u32);
		v43 = (((v28.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = a0.wrapping_add(340u64);
		v47 = (((v34 & ((!3u32)))) as i64);
		v50 = (((v28.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
		(((v44 as u64)) as *mut u32).write_unaligned(((v47.wrapping_add((((v50 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v43 != 0u32)) {
			'b6: {
				v60 = (((v39 & ((!7u32)))) as i64);
				v63 = (((v28.wrapping_add(((v39 as u64))) as u64)) as *const i32).read_unaligned();
				v67 = (v60.wrapping_add((((v63 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v68 = (0u32 < v43);
				if v68 {
					v92 = (((v28.wrapping_add(((v67.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v93 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(4608), v7, a0, 0u32);
					v94 = (v92 < v93);
					v97 = v94;
					break 'b6;
				} else {
					v97 = v68;
					break 'b6;
				}
			}
			'b15: {
				if v97 {
					v82 = 0u32;
					'l14: loop {
						v83 = v82.wrapping_add(1u32);
						v84 = any(&v7);
						if v84 {
							'b36: {
								v101 = (v83 < v43);
								if v101 {
									v108 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v83)) as u64))) as u64)) as *const i64).read_unaligned();
									v109 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(4608), v7, a0, 0u32);
									v110 = (v108 < v109);
									v113 = v110;
									break 'b36;
								} else {
									v113 = v101;
									break 'b36;
								}
							}
							if v113 {
								v82 = v83;
								continue 'l14;
							} else {
								v86 = v83;
								break 'b15;
							}
						} else {
							v86 = v83;
							break 'b15;
						}
					}
				} else {
					v86 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v87 = (v86 < v43);
				if v87 {
					v128 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v86)) as u64))) as u64)) as *const i64).read_unaligned();
					v129 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(4608), v7, a0, 0u32);
					v130 = (v128 == v129);
					v133 = v130;
					break 'b31;
				} else {
					v133 = v87;
					break 'b31;
				}
			}
			'b49: {
				if v133 {
					v117 = v86;
					'l48: loop {
						v118 = v117.wrapping_add(1u32);
						v119 = any(&v7);
						if v119 {
							'b73: {
								v137 = (v118 < v43);
								if v137 {
									v144 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v118)) as u64))) as u64)) as *const i64).read_unaligned();
									v145 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(4608), v7, a0, 0u32);
									v146 = (v144 == v145);
									v149 = v146;
									break 'b73;
								} else {
									v149 = v137;
									break 'b73;
								}
							}
							if v149 {
								v117 = v118;
								continue 'l48;
							} else {
								v121 = v118;
								break 'b49;
							}
						} else {
							v121 = v118;
							break 'b49;
						}
					}
				} else {
					v121 = v86;
					break 'b49;
				}
			}
			'b69: {
				if ((v86 > 0u32)) {
					v153 = v86.wrapping_sub(1u32);
					v156 = v153;
					break 'b69;
				} else {
					v156 = 0u32;
					break 'b69;
				}
			}
			'b82: {
				v158 = ((v156 as u64)).wrapping_mul(64u64);
				v160 = ((v121 as u64)).wrapping_mul(64u64);
				v161 = (v38 as u64);
				if ((v158 < v161)) {
					v164 = (v158 as u32);
					v167 = v164;
					break 'b82;
				} else {
					v167 = v38;
					break 'b82;
				}
			}
			if ((v160 < v161)) {
				v170 = (v160 as u32);
				(v71, v72) = (v170, v167);
				break 'b5;
			} else {
				(v71, v72) = (v38, v167);
				break 'b5;
			}
		} else {
			(v71, v72) = (v38, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v33.wrapping_add(72u32);
		v79 = (((v28.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			if ((v71 <= v79)) {
				v177 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				if ((v177 >= v74)) {
					'b33: {
						if ((0u32 < v74)) {
							(v184, v185) = (2685821657736338717u64, 0u32);
							'l32: loop {
								v186 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(4608), v7, a0, v185);
								v189 = ((v184 ^ ((v186 as u64)))).wrapping_mul(15485907386658061715u64);
								v190 = any(&v7);
								if v190 {
									v209 = v185.wrapping_add(1u32);
									if v190 {
										if ((v209 < v74)) {
											(v184, v185) = (v189, v209);
											continue 'l32;
										} else {
											v192 = v189;
											break 'b33;
										}
									} else {
										v192 = v189;
										break 'b33;
									}
								} else {
									v192 = v189;
									break 'b33;
								}
							}
						} else {
							v192 = 2685821657736338717u64;
							break 'b33;
						}
					}
					'b53: {
						v195 = (((v75 & ((!0u32)))) as i64);
						v198 = (((v28.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
						v202 = (v195.wrapping_add((((v198 as i64)).wrapping_mul((1i64 as i64)))) as u32);
						v204 = (v192.wrapping_shr(56u64 as u32) as u32);
						if ((v72 < v71)) {
							(v217, v218, v219, v220) = (v7, v72, splat(v71 as u32), v13);
							'l52: loop {
								'b70: {
									v224 = (((base_on(&v217, (v28.wrapping_add(((v202.wrapping_add(v218) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
									v226 = (((v224 as u32)) == v204);
									if v226 {
										v236 = i3751ecb62976d84f(cx, fp.wrapping_add(4608), v217, a0, v218, v74);
										v238 = bsl_r(v217, ceq_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
										v241 = v238;
										break 'b70;
									} else {
										v241 = splat(if v226 { u32::MAX } else { 0 });
										break 'b70;
									}
								}
								v242 = v241;
								v243 = and_r(v217, v242);
								v244 = bsl_r(v243, splat(v218 as u32), v219);
								v245 = orr_r(v220, v243);
								v246 = bic_r(v217, v245);
								v247 = any(&v246);
								if v247 {
									v249 = v218.wrapping_add(1u32);
									if v247 {
										if ((v249 < v71)) {
											(v217, v218, v219, v220) = (v246, v249, v244, v245);
											continue 'l52;
										} else {
											v228 = v244;
											break 'b53;
										}
									} else {
										v228 = v244;
										break 'b53;
									}
								} else {
									v228 = v244;
									break 'b53;
								}
							}
						} else {
							v228 = splat(v71 as u32);
							break 'b53;
						}
					}
					'b72: {
						v230 = clt_r(v228, splat(v71 as u32));
						v231 = and_r(v7, v230);
						v232 = any(&v231);
						if v232 {
							v257 = add_r(v228, splat(1u32 as u32));
							v258 = bsl_r(v231, v257, v228);
							(v267, v268) = (v231, v258);
							'l71: loop {
								'b87: {
									v269 = any(&v267);
									if v269 {
										v271 = clt_r(v268, splat(v71 as u32));
										v272 = v271;
										v273 = and_r(v267, v272);
										v274 = add_r(splat(v202 as u32), v268);
										v277 = ld_u8(base_on(&v273, 0u64.wrapping_add((v28 as u64))), ix_on(v273, v274), 1);
										v281 = and_r(v271, ceq_r(v277, splat(v204 as u32)));
										v282 = and_r(v267, v281);
										v283 = any(&v282);
										if v283 {
											v287 = bsl_r(v282, add_r(v268, splat(1u32 as u32)), v268);
											(v267, v268) = (v282, v287);
											continue 'l71;
										} else {
											(v290, v291) = (v231, v268);
											break 'b87;
										}
									} else {
										(v290, v291) = (v231, v268);
										break 'b87;
									}
								}
								'l87: loop {
									v292 = any(&v290);
									if v292 {
										'b96: {
											v294 = cgt_r(v291, v257);
											v295 = v294;
											v296 = and_r(v290, v295);
											v297 = any(&v296);
											if v297 {
												v301 = ic2405ba4b0945e16(cx, fp.wrapping_add(4608), v296, a0, sub_r(v291, splat(1u32 as u32)), v74);
												v303 = bsl_r(v296, cne_r(v301, splat((0i64 as i32) as u32)), v294);
												v306 = v303;
												break 'b96;
											} else {
												v306 = v294;
												break 'b96;
											}
										}
										v307 = v306;
										v308 = and_r(v290, v307);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, sub_r(v291, splat(1u32 as u32)), v291);
											(v290, v291) = (v308, v312);
											continue 'l87;
										} else {
											v261 = v291;
											break 'b72;
										}
									} else {
										v261 = v291;
										break 'b72;
									}
								}
							}
						} else {
							v261 = v228;
							break 'b72;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v7)] as u32));
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v7)] as u32));
					return ;
				} else {
					(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
					break 'b13;
				}
			} else {
				(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
				break 'b13;
			}
		} else {
			(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v318 = any(&v315);
			if v318 {
				v321 = clt_r(v316, v317);
				v322 = and_r(v315, v321);
				v323 = any(&v322);
				if v323 {
					v328 = add_r(v316, R([{ let r = 0usize; vshlq_u32(sub_r(v317, v316).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
					v330 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
					v331 = i6a7bdfb953900dfb(cx, fp.wrapping_add(4608), v322, a0, v328, splat(v330 as u32));
					v333 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v331.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v334 = and_r(v322, v333);
					v335 = bic_r(v322, v333);
					v337 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v316);
					v338 = bsl_r(v335, v328, v317);
					(v315, v316, v317) = (v322, v337, v338);
					continue 'l13;
				} else {
					(v341, v342) = (v7, v316);
					break 'b28;
				}
			} else {
				(v341, v342) = (v7, v316);
				break 'b28;
			}
		}
		'l28: loop {
			'b45: {
				v343 = any(&v341);
				if v343 {
					'b54: {
						v350 = clt_r(v342, splat(v38 as u32));
						v351 = v350;
						v352 = and_r(v341, v351);
						v353 = any(&v352);
						if v353 {
							v357 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v358 = ic2405ba4b0945e16(cx, fp.wrapping_add(4608), v352, a0, v342, v357);
							v360 = bsl_r(v352, ceq_r(v358, splat((0i64 as i32) as u32)), v350);
							v363 = v360;
							break 'b54;
						} else {
							v363 = v350;
							break 'b54;
						}
					}
					v364 = v363;
					v365 = and_r(v341, v364);
					v366 = any(&v365);
					if v366 {
						v369 = bsl_r(v365, add_r(v342, splat(1u32 as u32)), v342);
						(v341, v342) = (v365, v369);
						continue 'l28;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v316)[last(&v7)] as u32));
			(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v7)] as u32));
			return ;
		}
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7a658eb9be23242(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i8d253e8b04d11707(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `uglycl_op`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7be6f6affccec88(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 1]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7d549cde0418453(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v49) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v113 = v68.wrapping_add(8u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v51, v114);
					v117 = (((v71.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v119 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v51, ((v117 as u32)));
					ia68689ccfdca79f0(cx, fp.wrapping_add(20480), v103, v115, v119);
					v121 = (((v113 as u64)) as *const u32).read_unaligned();
					v122 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v51, v121);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v103, v59, v123);
					v126 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20480), v103, v122, v126);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7fa95e6fb917b47(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	ic1330ad1bec6ca81(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = i3da52405010071fc(cx, fp.wrapping_add(26624), v3, a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26624), v3, v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = i3da52405010071fc(cx, fp.wrapping_add(26624), v3, a0, v27);
	v29 = i96348c3230af5f4b(cx, fp.wrapping_add(26624), v3, v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = i3da52405010071fc(cx, fp.wrapping_add(26624), v3, a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = i67161d2263f8d011(cx, fp.wrapping_add(26624), v3, v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib80cbedead105e7d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v114: R<1>;
	let mut v109: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: u32;
	let mut v170: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v164: u32;
	let mut v167: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v45 = 0u32;
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v5) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v5, v61);
	v63 = bic_r(v5, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if v64 {
				if ((0u32 < v47)) {
					(v68, v69, v70) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l8: loop {
						'b13: {
							v76 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v77 = a4.wrapping_add(v76);
							v78 = a5.wrapping_add(v76);
							v82 = v77.wrapping_add((((32u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
							v83 = (((v82 as u64)) as *const u32).read_unaligned();
							v84 = (v83 == 0u32);
							if v84 {
								v97 = splat(if v84 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v94 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v95 = (v94 != 0u32);
									if v95 {
										v108 = splat(if v95 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v104 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v63, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b18;
									}
								}
								v109 = bsl_r(v63, v108, splat(if v84 { u32::MAX } else { 0 }));
								v97 = v109;
								break 'b13;
							}
						}
						'b19: {
							v98 = v97;
							v99 = and_r(v63, v98);
							v100 = any(&v99);
							if v100 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v99, v77, 0u32);
								v114 = v99;
								break 'b19;
							} else {
								v114 = v35;
								break 'b19;
							}
						}
						'b24: {
							v115 = bic_r(v63, v114);
							v116 = bic_r(v115, v62);
							v117 = any(&v116);
							if v117 {
								'b25: {
									v122 = a1.wrapping_add((((v68.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
									v125 = a2.wrapping_add(((v68.wrapping_mul(v52) as u64)));
									v126 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v53 as u64) as *const u8, (v126 as u64) as *mut u8, 176);
									v128 = (fp as u64).wrapping_add(32512);
									v129 = (fp as u64).wrapping_add(52224);
									i77993988416102d1(cx, fp.wrapping_add(37888), v116, v126, v122, v125, v128.wrapping_sub(v129));
									v133 = (((v128.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
									v135 = (((v128.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
									v136 = bsl_r(v116, splat(v133 as u32), v69);
									v137 = bsl_r(v116, splat(v135 as u32), v70);
									v139 = (((v122.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
									v140 = i3da52405010071fc(cx, fp.wrapping_add(37888), v116, v126, v139);
									v141 = v135;
									v142 = v133;
									v143 = ifc0e475e21441e4d(cx, fp.wrapping_add(37888), v116, v140, v141, v142);
									if v143 {
										v151 = 1u32;
										break 'b25;
									} else {
										v151 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v82 as u64)) as *mut u32).write_unaligned(v151);
									if v143 {
										v157 = v77.wrapping_add((((160u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
										v158 = (((v157 as u64)) as *const u32).read_unaligned();
										(((v157 as u64)) as *mut u32).write_unaligned(v158.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v143 {
										v164 = i46b28db066d20472(cx, fp.wrapping_add(20480), v116, v53, v122, v125, v77, v78);
										v167 = v164;
										break 'b37;
									} else {
										v167 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v116, v77, v167);
								(v146, v147) = (v136, v137);
								break 'b24;
							} else {
								(v146, v147) = (v69, v70);
								break 'b24;
							}
						}
						if v64 {
							v170 = v68.wrapping_add(1u32);
							if v64 {
								if ((v170 < v47)) {
									(v68, v69, v70) = (v170, v146, v147);
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		if v64 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v63);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib881d14b94fe8edb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i28171d8e7be69bb0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib882a460fa33ed31(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	'b5: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i028ee403d80374fc(cx, fp.wrapping_add(2560), v4, a0, a2);
				v21 = lda_u32(add64(v19, splat64(4u64 as u64)), v4);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = and_r(v4, v23);
				v25 = any(&v24);
				if v25 {
					v31 = i3437d6a9cb808ee9(cx, fp.wrapping_add(2560), v24, v19, a1);
					(v34, v35) = (v24, v31);
					break 'b6;
				} else {
					(v34, v35) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v36 = bic_r(v4, v34);
			v37 = any(&v36);
			if v37 {
				v39 = i028ee403d80374fc(cx, fp.wrapping_add(2560), v36, a0, splat(0u32 as u32));
				v40 = i3437d6a9cb808ee9(cx, fp.wrapping_add(2560), v36, v39, a1);
				v42 = ib617dd8545fa088d(cx, fp.wrapping_add(2560), v36, add64(v19, splat64(8u64 as u64)), a1);
				v44 = lda_u32(add64(v19, splat64(0u64 as u64)), v36);
				v45 = ceq_r(v44, splat(0u32 as u32));
				v48 = orr_r(v45, cge_r(v44, splat(63u32 as u32)));
				v49 = and_r(v36, v48);
				v51 = bsl_w(v49, add64(v42, v40), v35);
				v52 = orr_r(v34, v49);
				v53 = bic_r(v36, v52);
				v54 = any(&v53);
				if v54 {
					v58 = ib617dd8545fa088d(cx, fp.wrapping_add(2560), v53, add64(v19, splat64(72u64 as u64)), a1);
					v59 = cat_w(v44, R([vdupq_n_u32(0); 1]));
					v64 = add64(v58, and_r(v40, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v59), splat(63))), splat64(1u64 as u64))));
					v69 = shlv64(add64(v42, sarv64(v40, and_r(lo::<1, 2>(cat_w(v44, R([vdupq_n_u32(0); 1]))), splat(63)))), and_r(lo::<1, 2>(v59), splat(63)));
					v73 = bsl_w(v53, orr_r(v69, v64), v51);
					v29 = v73;
					break 'b5;
				} else {
					v29 = v51;
					break 'b5;
				}
			} else {
				v29 = v35;
				break 'b5;
			}
		} else {
			v27 = i34f02944c5d0bbaa(cx, fp.wrapping_add(0), v4, v13, a1, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8913e9ea2aab01c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	let mut v26: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v26 = (((v8.wrapping_add(((v21.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v26;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib89a9cfaa4d50177(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v12: u64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v15 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v1, a2), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a2, splat(4u32 as u32));
			v25 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i1e14d35cbd9abdce(cx, fp.wrapping_add(10752), v18, a0, a1, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v8 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a2, splat(8u32 as u32));
			v35 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v37 = add_r(a2, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `row_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8c0de2fae593191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v24: u8;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		if ((0u32 < v13)) {
			(v18, v19, v20, v21) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				v24 = (((base_on(&v18, (v15.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v25 = (v24 as u32);
				v26 = i97edfed9e4ded1ff(cx, fp.wrapping_add(7168), v18, a0, a1, v25);
				v27 = i97edfed9e4ded1ff(cx, fp.wrapping_add(7168), v18, a2, a3, v25);
				v29 = ne64(v26, v27);
				v30 = and_r(v18, v29);
				v32 = bsl_r(v30, lt64s(v26, v27), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v19.wrapping_add(1u32);
					if v35 {
						if ((v44 < v13)) {
							(v18, v19, v20, v21) = (v34, v44, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v7, splat(if v11 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v1, v37);
	return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8dde2d0a5320b40(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = id4db7cafcfdc378e(cx, fp.wrapping_add(2048), v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8e5324f30ba8a7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = (fp as u64).wrapping_add(21248);
			v21 = (fp as u64).wrapping_add(66560);
			ia4ded9d5d286bccc(cx, fp.wrapping_add(34816), v1, a0, v15, 0u32, a1, 1u32, a2, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(21248), 384);
			v25 = (l64(v24)[first(&v1) & 7] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 384), [(v20 as u64); 8], &v1, 384);
			v28 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34816), v1, v19);
			(v32, v33, v34, v35, v36) = (v1, v28, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v37 = any(&v32);
				if v37 {
					v40 = cne_r(v33, splat(4294967295u32 as u32));
					v41 = and_r(v32, v40);
					v42 = any(&v41);
					if v42 {
						'b11: {
							v45 = i39a77b21ccc7692f(cx, fp.wrapping_add(34816), v41, a0, splat(v15 as u32), v33, splat(2u32 as u32));
							v46 = i39a77b21ccc7692f(cx, fp.wrapping_add(34816), v41, a0, splat(v15 as u32), v33, splat(3u32 as u32));
							v47 = (!a3);
							if v47 {
								v50 = lt64s(a4, v45);
								v51 = eq64(a4, v45);
								v56 = bsl_r(v41, ceq_r(orr_r(v50, and_r(v51, lt64s(a5, v46))), R([vdupq_n_u32(0); 1])), splat(if v47 { u32::MAX } else { 0 }));
								v59 = v56;
								break 'b11;
							} else {
								v59 = splat(if v47 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v41, v60);
							v62 = bic_r(v41, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v34, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v45, v35);
										v76 = eq64(v45, v35);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v46, v36))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v33, v34);
								v87 = bsl_w(v85, v45, v35);
								v88 = bsl_w(v85, v46, v36);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v34, v35, v36);
								break 'b16;
							}
						}
						if v42 {
							v90 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34816), v41, v19);
							(v32, v33, v34, v35, v36) = (v41, v90, v71, v72, v73);
							continue 'l4;
						} else {
							v30 = v71;
							break 'b3;
						}
					} else {
						v30 = v34;
						break 'b3;
					}
				} else {
					v30 = v34;
					break 'b3;
				}
			}
		}
	}
	return v30;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f5301a29079498(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32_o(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i1e9cef0f8b145824(cx, fp.wrapping_add(10240), v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i3508fba008ca320f(cx, fp.wrapping_add(10240), v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8f6464cb4dd691d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v27: bool;
	let mut v28: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v40: i64;
	let mut v43: i32;
	let mut v47: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v85: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v96: u64;
	let mut v191: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v194: u32;
	let mut v198: u64;
	let mut v200: u64;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v104: u32;
	let mut v108: u32;
	let mut v110: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v180: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: u32;
	let mut v161: u32;
	let mut v140: u32;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: u32;
	let mut v154: u64;
	let mut v155: R<2>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v27 = false;
		v28 = a3.wrapping_add(40u32);
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v37 = v28.wrapping_add(24u32);
		v40 = (((v37 & ((!7u32)))) as i64);
		v43 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const i32).read_unaligned();
		v47 = (v40.wrapping_add((((v43 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v50 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		v52 = v51.checked_div(4u32).unwrap_or(0);
		v55 = 1u64.wrapping_shl(((v52 as u64)) as u32).wrapping_sub(1u64);
		v56 = (v32 as u64);
		v57 = v55.wrapping_shl(v56 as u32);
		v59 = (v51.checked_rem(4u32).unwrap_or(0) as u64);
		v65 = v57.wrapping_add(v59.wrapping_mul(1u64.wrapping_shl(((v32.wrapping_add(v52).wrapping_sub(2u32) as u64)) as u32)));
		v66 = (a4 as u64);
		if ((v65 < v66)) {
			(v69, v70, v71, v72) = (v4, v51, splat(if v27 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b9: {
					if ((v70 >= 96u32)) {
						v82 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v71);
						v83 = orr_r(v72, v69);
						(v87, v88) = (v83, v82);
						break 'b9;
					} else {
						v85 = any(&v69);
						if v85 {
							'b21: {
								v96 = 1u64.wrapping_shl(((v32.wrapping_add(v70.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32);
								if v85 {
									if ((0u32 < v36)) {
										(v99, v100, v101, v102) = (v69, 0u32, v71, v72);
										'l24: loop {
											'b29: {
												v104 = v47.wrapping_add(v100.wrapping_mul(776u32));
												v108 = (((base_on(&v99, (a0.wrapping_add(((v104.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v110 = v96.wrapping_mul(((v108 as u64)));
												if ((v110 > ((4292870144u32 as u64)))) {
													v124 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v101);
													v125 = orr_r(v102, v99);
													(v129, v130) = (v125, v124);
													break 'b29;
												} else {
													v127 = any(&v99);
													if v127 {
														'b38: {
															v134 = (v110 as u32);
															if ((v134 >= 16384u32)) {
																v140 = 16384u32;
																break 'b38;
															} else {
																v140 = 64u32;
																break 'b38;
															}
														}
														v141 = i9454ca8058c30ca2(cx, fp.wrapping_add(4608), v99, a1, a2, v134, v140);
														v143 = ceq_r(v141, splat(4294967295u32 as u32));
														v144 = and_r(v99, v143);
														v145 = bsl_r(v144, splat(if false { u32::MAX } else { 0 }), v101);
														v146 = orr_r(v102, v144);
														v147 = bic_r(v99, v146);
														v148 = any(&v147);
														if v148 {
															v150 = v104.wrapping_add(8u32);
															v154 = a0.wrapping_add(((v150.wrapping_add(8u32.wrapping_mul(v70)) as u64)));
															v155 = cat_w(v141, R([vdupq_n_u32(0); 1]));
															(((v154 as u64)) as *mut i64).write_unaligned((l64(sub64(v155, splat64(((v104 as i64)) as u64)))[last(&v147)] as i64));
															(v129, v130) = (v146, v145);
															break 'b29;
														} else {
															(v129, v130) = (v146, v145);
															break 'b29;
														}
													} else {
														(v129, v130) = (v102, v101);
														break 'b29;
													}
												}
											}
											v131 = bic_r(v99, v129);
											v132 = any(&v131);
											if v132 {
												v161 = v100.wrapping_add(1u32);
												if v132 {
													if ((v161 < v36)) {
														(v99, v100, v101, v102) = (v131, v161, v130, v129);
														continue 'l24;
													} else {
														(v114, v115) = (v129, v130);
														break 'b21;
													}
												} else {
													(v114, v115) = (v129, v130);
													break 'b21;
												}
											} else {
												(v114, v115) = (v129, v130);
												break 'b21;
											}
										}
									} else {
										(v114, v115) = (v72, v71);
										break 'b21;
									}
								} else {
									(v114, v115) = (v72, v71);
									break 'b21;
								}
							}
							v116 = bic_r(v69, v114);
							v117 = any(&v116);
							if v117 {
								v169 = v70.wrapping_add(1u32);
								(((v50 as u64)) as *mut u32).write_unaligned(v169);
								v173 = a0.wrapping_add(((v28.wrapping_add(4u32) as u64)));
								v174 = v169.checked_div(4u32).unwrap_or(0);
								v178 = 1u64.wrapping_shl(((v174 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v56 as u32);
								v180 = (v169.checked_rem(4u32).unwrap_or(0) as u64);
								(((v173 as u64)) as *mut u32).write_unaligned(((v178.wrapping_add(v180.wrapping_mul(1u64.wrapping_shl(((v32.wrapping_add(v174).wrapping_sub(2u32) as u64)) as u32))) as u32)));
								(v87, v88) = (v114, v115);
								break 'b9;
							} else {
								(v87, v88) = (v114, v115);
								break 'b9;
							}
						} else {
							(v87, v88) = (v72, v71);
							break 'b9;
						}
					}
				}
				v89 = bic_r(v69, v87);
				v90 = any(&v89);
				if v90 {
					v191 = v70.wrapping_add(1u32);
					if v90 {
						v194 = v191.checked_div(4u32).unwrap_or(0);
						v198 = 1u64.wrapping_shl(((v194 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v56 as u32);
						v200 = (v191.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v198.wrapping_add(v200.wrapping_mul(1u64.wrapping_shl(((v32.wrapping_add(v194).wrapping_sub(2u32) as u64)) as u32))) < v66)) {
							(v69, v70, v71, v72) = (v89, v191, v88, v87);
							continue 'l3;
						} else {
							(v75, v76) = (v87, v88);
							break 'b4;
						}
					} else {
						(v75, v76) = (v87, v88);
						break 'b4;
					}
				} else {
					(v75, v76) = (v87, v88);
					break 'b4;
				}
			}
		} else {
			(v75, v76) = (v14, splat(if v27 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v77 = bic_r(v4, v75);
		v78 = any(&v77);
		if v78 {
			v214 = a0.wrapping_add(((v28.wrapping_add(0u32) as u64)));
			v215 = (((v214 as u64)) as *const u32).read_unaligned();
			(((v214 as u64)) as *mut u32).write_unaligned(v215.wrapping_add(a4));
			v218 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v76);
			v221 = v218;
			break 'b12;
		} else {
			v221 = v76;
			break 'b12;
		}
	}
	return v221;
}

/// `ch_is_agg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib92b1ea119b711bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = (l64(a1)[first(&v1) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
			v20 = i2a8758219f01828e(cx, fp.wrapping_add(8192), v1, a0, v19, a2, splat(4u32 as u32));
			v22 = lda_u32_o(add64(a1, splat64(432u64 as u64)), v1);
			v24 = eq64(v20, cat_w(v22, R([vdupq_n_u32(0); 1])));
			v28 = v24;
			break 'b3;
		} else {
			v26 = i4662ff07e60e3e6a(cx, fp.wrapping_add(0), v1, v7, v11, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib97d666d5eac785f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5a21ffe046ad42f4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98c7d81f1ec0611(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v39 = i6c2029adf23c09f0(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i103b8b3bce299b15(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = ifccd386034467c49(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i7acbdd3063e0bc19(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9bb908e5670916f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9d8fa1e59432064(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i440a6da425465b1f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba12da30d9275adc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v1) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i1174481c5e08aa62(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(v25);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v1, v28);
			v30 = bic_r(v1, v29);
			v31 = any(&v30);
			if v31 {
				v39 = i51a28812e69dc0aa(cx, fp.wrapping_add(2048), v30, a0, a1, a2, (lo::<1, 2>(shr64(v25, (32u64 as u32) % 64))), v26, 0u32, 1u32, a3);
				v41 = clt_r(v39, splat(1u32 as u32));
				v42 = bic_r(v30, v41);
				v44 = bsl_r(v30, bsl_r(v42, v39, splat(1u32 as u32)), splat(1u32 as u32));
				v35 = v44;
				break 'b5;
			} else {
				v35 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v33 = i0057f6743e0fcda8(cx, fp.wrapping_add(0), v1, v9, v13, v18, a3);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba1d3d6b96643c9d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v10 = i5662cc0c6eb3fcbe(cx, fp.wrapping_add(1536), v1, a0, a1, a2, a3);
		v11 = i1174481c5e08aa62(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3);
		v12 = lo::<1, 2>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = i51a28812e69dc0aa(cx, fp.wrapping_add(3584), v16, a0, a1, a2, (lo::<1, 2>(shr64(v11, (32u64 as u32) % 64))), v12, 2u32, 3u32, a3);
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba290f422945b92d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba5675c46bc62d2c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v97: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(({ let w0 = words1(a5); let w1 = words1(v11); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), v11);
	v15 = mul_r(({ let w0 = words1(a5); let w1 = words1(a4); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), a4);
	v20 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v77 = add_r(v61, R([{ let r = 0usize; vshlq_u32(sub_r(v62, v61).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 1]))), v71);
											v83 = ia9fd2a26a2119b17(cx, fp.wrapping_add(19456), v71, a0, v82, v20);
											v84 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v20)));
											v90 = and_r(v71, v89);
											v91 = bic_r(v71, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v61);
											v94 = bsl_r(v91, v77, v62);
											(v60, v61, v62) = (v71, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v97 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v97, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iba5ed72b99be257e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(55808);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(38912), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = v79.wrapping_add(360u64);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = cne_r(v94, splat(0u32 as u32));
				v108 = and_r(v103, v107);
				v109 = orr_r(v102, v108);
				v110 = bic_r(v103, v109);
				v111 = any(&v110);
				if v111 {
					'b14: {
						v114 = (fp as u64).wrapping_add(19968);
						v115 = (fp as u64).wrapping_add(58880);
						ic1330ad1bec6ca81(cx, fp.wrapping_add(38912), v110, v53, v68, v71, false, v114.wrapping_sub(v115));
						v119 = (((v114.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v120 = v68.wrapping_add(4u64);
						v121 = (((v120 as u64)) as *const u32).read_unaligned();
						v122 = i3da52405010071fc(cx, fp.wrapping_add(38912), v110, v53, v121);
						v123 = (fp as u64).wrapping_add(33792);
						v124 = (fp as u64).wrapping_add(41984);
						i7e58f0dc5a9ddae0(cx, fp.wrapping_add(38912), v110, v122, v119, v123.wrapping_sub(v124));
						v128 = (((v123.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v129 = (((v120 as u64)) as *const u32).read_unaligned();
						v130 = i3da52405010071fc(cx, fp.wrapping_add(38912), v110, v53, v129);
						v131 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v133 = (((v131 as u64)) as *const u64).read_unaligned();
						v135 = (((v133.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v135 != 0u32)))) {
							ie87627a6b30b2089(cx, fp.wrapping_add(38912), v110, v114, v130);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						i1975d3fffb436105(cx, fp.wrapping_add(38912), v110, v114, v123, v130, 0u64);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v145 = (((v131 as u64)) as *const u64).read_unaligned();
						v147 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v147 != 0u32)))) {
							v151 = v79.wrapping_add(372u64);
							v153 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v151 as u64)) as *mut u32).write_unaligned(((v153 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v159 = (((v131 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v161 != 0u32)) {
						v165 = (((v128.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v165)));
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
	}
}

