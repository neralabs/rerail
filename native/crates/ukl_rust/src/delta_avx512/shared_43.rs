//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83a4653e9c6f9afa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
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
					v93 = ibccc90ca85e88690(cx, fp.wrapping_add(4608), v7, a0, 0u32);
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
									v109 = ibccc90ca85e88690(cx, fp.wrapping_add(4608), v7, a0, 0u32);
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
					v129 = ibccc90ca85e88690(cx, fp.wrapping_add(4608), v7, a0, 0u32);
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
									v145 = ibccc90ca85e88690(cx, fp.wrapping_add(4608), v7, a0, 0u32);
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
								v186 = ibccc90ca85e88690(cx, fp.wrapping_add(4608), v7, a0, v185);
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
										v236 = ie4728be349c69a1c(cx, fp.wrapping_add(4608), v217, a0, v218, v74);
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
												v301 = i35bef18e0c0e1cfb(cx, fp.wrapping_add(4608), v296, a0, sub_r(v291, splat(1u32 as u32)), v74);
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
					v331 = i4a86944f0665ee75(cx, fp.wrapping_add(4608), v322, a0, v328, splat(v330 as u32));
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
							v358 = i35bef18e0c0e1cfb(cx, fp.wrapping_add(4608), v352, a0, v342, v357);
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

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83af6818abe595aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v46: R<1>;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<1>;
	let mut v65: R<1>;
	let mut v63: R<1>;
	let mut v70: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v29: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `wv_pcol`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83e4b9cbacb7416a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v84: u32;
	'b4: {
		v0 = k;
		v14 = add64(a0, splat64(260u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(4294967295u32 as u32), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v37 = add64(a0, splat64(176u64 as u64));
						v38 = lda_u64(v37, v26);
						v39 = lda_u32(v14, v26);
						v43 = lda_u32(add64(v38, cat_w(add_r(v39, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v26);
						v45 = clt_r(splat(v27 as u32), v43);
						v46 = and_r(v26, v45);
						v47 = any(&v46);
						if v47 {
							v50 = lda_u32(v14, v46);
							v54 = add_r(v50, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))) as u32));
							v55 = lda_u64(v37, v46);
							v59 = lda_u32(add64(v55, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
							v60 = lda_u64(v37, v46);
							v63 = lda_u32(add64(v60, cat_w(v54, R([vdupq_n_u32(0); 1]))), v46);
							v64 = ceq_r(v63, splat(2u32 as u32));
							v65 = v64;
							v66 = and_r(v46, v65);
							v67 = and_r(v59, splat(255u32 as u32));
							v69 = lda_u32(add64(a0, splat64(276u64 as u64)), v66);
							v71 = and_r(v64, ceq_r(v67, v69));
							v76 = and_r(v71, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v59.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), a2));
							v77 = and_r(v46, v76);
							v78 = bsl_r(v77, splat(v27 as u32), v28);
							v79 = orr_r(v29, v77);
							v80 = bic_r(v46, v79);
							v81 = any(&v80);
							if v81 {
								v84 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v80, v84, v78, v79);
								continue 'l3;
							} else {
								(v32, v33) = (v79, v78);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8468937d81203f1d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v193: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u32;
	let mut v207: u32;
	let mut v210: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v224: R<1>;
	let mut v230: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u32;
	let mut v242: u32;
	let mut v244: u32;
	let mut v247: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<1>;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v304: u32;
	let mut v310: u32;
	let mut v311: u64;
	let mut v313: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<1>;
	let mut v341: u32;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u32;
	let mut v358: u32;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v370: u32;
	let mut v372: R<1>;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: u32;
	let mut v392: u32;
	let mut v395: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v14, v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v14) & 15] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v14, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v14, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v14, v112);
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v117 = v82.wrapping_add(20u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v118.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v125 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v126 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v125);
						v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v129 = 320u32.wrapping_add(v128);
						v131 = (((v126.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v133 = v129.wrapping_sub(v131).checked_div(4u32).unwrap_or(0);
						v136 = v133;
						break 'b12;
					} else {
						v136 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v138 = clt_r(v105, splat(v136 as u32));
					v139 = and_r(v114, v138);
					v140 = any(&v139);
					if v140 {
						v142 = v79.wrapping_add(20u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v139, v64, v143);
						v145 = (((v142 as u64)) as *const u32).read_unaligned();
						v146 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v139, v64, v145);
						v148 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v150, 1, v139, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v156 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v156.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v162 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v163 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v162);
						v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v166 = 320u32.wrapping_add(v165);
						v168 = (((v163.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v170 = v166.wrapping_sub(v168).checked_div(4u32).unwrap_or(0);
						v173 = v170;
						break 'b18;
					} else {
						v173 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v175 = clt_r(v105, splat(v173 as u32));
					v176 = and_r(v114, v175);
					v177 = any(&v176);
					if v177 {
						v179 = v79.wrapping_add(24u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v176, v64, v180);
						v182 = (((v179 as u64)) as *const u32).read_unaligned();
						v183 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v176, v64, v182);
						v185 = (((v183.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v187 = add_r(splat(v185 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v181 as u64))) as *mut u8, v187, 1, v176, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v193 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v193.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v199 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v200 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = 320u32.wrapping_add(v202);
						v205 = (((v200.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v207 = v203.wrapping_sub(v205).checked_div(4u32).unwrap_or(0);
						v210 = v207;
						break 'b24;
					} else {
						v210 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v212 = clt_r(v105, splat(v210 as u32));
					v213 = and_r(v114, v212);
					v214 = any(&v213);
					if v214 {
						v216 = v79.wrapping_add(28u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v213, v64, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v213, v64, v219);
						v222 = (((v220.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v218 as u64))) as *mut u8, v224, 1, v213, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v230 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v230.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v236 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v237 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v236);
						v239 = (((v237.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v240 = 320u32.wrapping_add(v239);
						v242 = (((v237.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v244 = v240.wrapping_sub(v242).checked_div(4u32).unwrap_or(0);
						v247 = v244;
						break 'b30;
					} else {
						v247 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v249 = clt_r(v105, splat(v247 as u32));
					v250 = and_r(v114, v249);
					v251 = any(&v250);
					if v251 {
						v253 = v79.wrapping_add(32u64);
						v254 = (((v253 as u64)) as *const u32).read_unaligned();
						v255 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v250, v64, v254);
						v256 = (((v253 as u64)) as *const u32).read_unaligned();
						v257 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v250, v64, v256);
						v259 = (((v257.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v261 = add_r(splat(v259 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v255 as u64))) as *mut u8, v261, 1, v250, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v267 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v267.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v273 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v274 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v273);
						v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v277 = 320u32.wrapping_add(v276);
						v279 = (((v274.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v281 = v277.wrapping_sub(v279).checked_div(4u32).unwrap_or(0);
						v284 = v281;
						break 'b36;
					} else {
						v284 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v286 = clt_r(v105, splat(v284 as u32));
					v287 = and_r(v114, v286);
					v288 = any(&v287);
					if v288 {
						v290 = v79.wrapping_add(36u64);
						v291 = (((v290 as u64)) as *const u32).read_unaligned();
						v292 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v287, v64, v291);
						v293 = (((v290 as u64)) as *const u32).read_unaligned();
						v294 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v287, v64, v293);
						v296 = (((v294.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v298 = add_r(splat(v296 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v292 as u64))) as *mut u8, v298, 1, v287, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v304 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v304.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v310 = (((v79.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v311 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v310);
						v313 = (((v311.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v314 = 320u32.wrapping_add(v313);
						v316 = (((v311.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v318 = v314.wrapping_sub(v316).checked_div(4u32).unwrap_or(0);
						v321 = v318;
						break 'b42;
					} else {
						v321 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v323 = clt_r(v105, splat(v321 as u32));
					v324 = and_r(v114, v323);
					v325 = any(&v324);
					if v325 {
						v327 = v79.wrapping_add(40u64);
						v328 = (((v327 as u64)) as *const u32).read_unaligned();
						v329 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v324, v64, v328);
						v330 = (((v327 as u64)) as *const u32).read_unaligned();
						v331 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v324, v64, v330);
						v333 = (((v331.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v335 = add_r(splat(v333 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v329 as u64))) as *mut u8, v335, 1, v324, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v341 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v341.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v347 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v348 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v347);
						v350 = (((v348.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v351 = 320u32.wrapping_add(v350);
						v353 = (((v348.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v355 = v351.wrapping_sub(v353).checked_div(4u32).unwrap_or(0);
						v358 = v355;
						break 'b48;
					} else {
						v358 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v360 = clt_r(v105, splat(v358 as u32));
					v361 = and_r(v114, v360);
					v362 = any(&v361);
					if v362 {
						v364 = v79.wrapping_add(44u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						v366 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v361, v64, v365);
						v367 = (((v364 as u64)) as *const u32).read_unaligned();
						v368 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v361, v64, v367);
						v370 = (((v368.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v372 = add_r(splat(v370 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v366 as u64))) as *mut u8, v372, 1, v361, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v378 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v378.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v384 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v385 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v114, v64, v384);
						v387 = (((v385.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v388 = 320u32.wrapping_add(v387);
						v390 = (((v385.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v392 = v388.wrapping_sub(v390).checked_div(4u32).unwrap_or(0);
						v395 = v392;
						break 'b54;
					} else {
						v395 = 0u32;
						break 'b54;
					}
				}
				v397 = clt_r(v105, splat(v395 as u32));
				v398 = and_r(v114, v397);
				v399 = any(&v398);
				if v399 {
					v401 = v79.wrapping_add(48u64);
					v402 = (((v401 as u64)) as *const u32).read_unaligned();
					v403 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v398, v64, v402);
					v404 = (((v401 as u64)) as *const u32).read_unaligned();
					v405 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v398, v64, v404);
					v407 = (((v405.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v409 = add_r(splat(v407 as u32), mul_r(splat(4u32 as u32), v105));
					stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v409, 1, v398, splat(0u32 as u32));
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

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84959bdc85db66cc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 15] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(splat(v29 as u32), v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, splat64(((v29 as u64)) as u64)), v43);
							v52 = v51;
							v53 = i005962bb8fe9c4a7(cx, fp.wrapping_add(7168), v43, a0, a1, v52);
							v54 = i005962bb8fe9c4a7(cx, fp.wrapping_add(7168), v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v29.wrapping_add(1u32);
								(v28, v29, v30, v31) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = i689e774791317119(cx, fp.wrapping_add(0), v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84a132d2d98250bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = iedfe49ad97ed407a(cx, fp.wrapping_add(3072), v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84b2036504eb5dca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v19: i32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v77: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v106: u32;
	v3 = k;
	v19 = 0i32;
	v20 = 0u64;
	v21 = 0u32;
	v22 = false;
	(v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v3, a1, 0u32, splat64(v20 as u64), splat(v21 as u32), splat(v21 as u32), splat(v21 as u32), splat(if v22 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v33 = any(&v24);
			if v33 {
				v37 = cne_r(v25, splat(4294967295u32 as u32));
				v40 = and_r(v37, splat(if ((v26 < 65u32)) { u32::MAX } else { 0 }));
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = fla((fp as u64).wrapping_add(7168), 80);
						v46 = (fp as u64).wrapping_add(7168);
						v47 = (fp as u64).wrapping_add(22016);
						i66d9b3ba0075fbd4(cx, fp.wrapping_add(13312), v41, a0, v25, v46.wrapping_sub(v47));
						v51 = ld_u64(((fp as u64).wrapping_add(7168).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v53 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v57 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v59 = cne_r(ld_u8(((fp as u64).wrapping_add(7168).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v60 = bsl_w(v41, v51, v27);
						v61 = bsl_r(v41, v53, v28);
						v62 = bsl_r(v41, v55, v29);
						v63 = bsl_r(v41, v57, v30);
						v64 = bsl_r(v41, v59, v31);
						v66 = (((a2 as u32)) & 15u32);
						v67 = v64;
						v68 = and_r(v41, v67);
						v69 = bic_r(v41, v67);
						v70 = any(&v68);
						if v70 {
							'b12: {
								v73 = (a3 > 0u32);
								if v73 {
									v83 = lda_u64(add64(v60, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v66)) as u64)) as u64)), v68);
									v85 = bsl_r(v68, ne64(v83, splat64(0u64 as u64)), splat(if v73 { u32::MAX } else { 0 }));
									v88 = v85;
									break 'b12;
								} else {
									v88 = splat(if v73 { u32::MAX } else { 0 });
									break 'b12;
								}
							}
							v89 = and_r(v88, splat(1));
							v76 = v89;
							break 'b11;
						} else {
							v76 = splat(v19 as u32);
							break 'b11;
						}
					}
					'b15: {
						v77 = any(&v69);
						if v77 {
							v91 = i215f1c4c1bdcccf7(cx, fp.wrapping_add(13312), v69, v45, splat64(a2 as u64), splat(a3 as u32));
							v93 = bsl_r(v69, and_r(v91, splat(1)), v76);
							v96 = v93;
							break 'b15;
						} else {
							v96 = v76;
							break 'b15;
						}
					}
					v98 = cne_r(v96, R([vdupq_n_u32(0); 1]));
					v99 = bic_r(v41, v98);
					v104 = bsl_w(v41, add64(v32, bsl_w(v99, cat_w(sub_r(v62, v61), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v32);
					if v42 {
						v106 = v26.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30, v31, v32) = (v41, v63, v106, v60, v61, v62, v63, v64, v104);
						continue 'l1;
					} else {
						v35 = v104;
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

/// `wv_group_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84f1fe298cb8d80b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v56: u64;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	'b3: {
		v0 = k;
		v15 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, a8), 1);
		v16 = cne_r(v15, splat(2u32 as u32));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ic0ed560d8368291f(cx, fp.wrapping_add(19968), v18, a1, a6, a7, a8);
			v22 = bsl_r(v18, v21, v16);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v16;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v0, v26);
		v28 = bic_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			v31 = fla((fp as u64).wrapping_add(9216), 4);
			v56 = (fp as u64).wrapping_add(9216);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v28, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v33 = fla((fp as u64).wrapping_add(9472), 4);
			{ let p = ((fp as u64).wrapping_add(9472)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v28.0[r], v.0[r], o)); } }
			v35 = (fp as u64).wrapping_add(9984);
			v36 = (fp as u64).wrapping_add(47616);
			ie01c505effd3bd5d(cx, fp.wrapping_add(19968), v28, a0, a1, a2, a3, a4, a5, a6, v35.wrapping_sub(v36));
			v39 = fla((fp as u64).wrapping_add(9984), 296);
			v40 = (l64(v39)[first(&v28) & 15] as u64);
			core::ptr::copy((v40 as u64) as *const u8, (v35 as u64) as *mut u8, 296);
			v42 = i77296ff775dc9208(cx, fp.wrapping_add(19968), v28, splat64(v35 as u64), a7, a8, v56, v33);
			v43 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)) as *const u32).add(16 * r)) }]);
			v45 = cne_r(v42, splat(4294967295u32 as u32));
			v46 = and_r(v28, v45);
			v47 = bic_r(v28, v45);
			v48 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v51 = bsl_r(v28, add_r(v43, bsl_r(v47, splat(0u32 as u32), v48)), splat(0u32 as u32));
			v54 = v51;
			break 'b6;
		} else {
			v54 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v54;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84f24d96b9cbb69e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85726ac7d9e6a363(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(0), v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d0c843fbf8c259(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(200u64);
				v44 = (fp as u64).wrapping_add(11264);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(11304);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(11308);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = idccd2fb177287fd7(cx, fp.wrapping_add(11264), v40, v17, a2, a3, a4);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d9ada08697f19e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v25: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v32: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v33: R<1>;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v11 = i2429847dcbf64067(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v13 = lo::<1, 2>(shr64(v11, (32u64 as u32) % 64));
		v14 = lo::<1, 2>(v11);
		v16 = ceq_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i4935ea45c8e8bdb8(cx, fp.wrapping_add(3072), v18, a0, v13, 0u32, 4u32);
			v22 = lo::<1, 2>(v21);
			(v27, v28, v29) = (v18, 1u32, v22);
			'l3: loop {
				'b9: {
					v30 = any(&v27);
					if v30 {
						v36 = cle_r(splat(v28 as u32), v14);
						v37 = and_r(v27, v36);
						v38 = any(&v37);
						if v38 {
							v43 = i9e4acc3a99a1aa1b(cx, fp.wrapping_add(3072), v37, a0, a1, a2, v13, v28, 1u32, 2u32, add_r(sub_r(a3, v14), splat(v28 as u32)));
							v45 = bsl_r(v37, add_r(v29, v43), v29);
							v46 = bic_r(v37, v17);
							v47 = any(&v46);
							if v47 {
								v50 = v28.wrapping_add(1u32);
								(v27, v28, v29) = (v46, v50, v45);
								continue 'l3;
							} else {
								v32 = v45;
								break 'b9;
							}
						} else {
							v32 = v29;
							break 'b9;
						}
					} else {
						v32 = v29;
						break 'b9;
					}
				}
				v33 = bsl_r(v18, v32, splat(0u32 as u32));
				v25 = v33;
				break 'b4;
			}
		} else {
			v25 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v25;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85e9a0bd5e987a67(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v1 = k;
		v9 = 0u32;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(8u64 as u64));
				v18 = lda_u64(v17, v1);
				v19 = add64(a0, splat64(40u64 as u64));
				v20 = lda_u64(v17, v1);
				v21 = ib9b841e67f2b2c00(cx, fp.wrapping_add(1536), v1, v18, v19, v20, a1);
				v22 = add64(a0, splat64(24u64 as u64));
				v23 = lda_u64(v22, v1);
				v25 = lda_u32_o(add64(v23, splat64(328u64 as u64)), v1);
				v27 = clt_r(v21, v25);
				v28 = and_r(v1, v27);
				v29 = bic_r(v1, v27);
				v30 = any(&v28);
				if v30 {
					v36 = lda_u64(v22, v28);
					v41 = lda_u32_o(add64(v36, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v28);
					v44 = v41;
					break 'b6;
				} else {
					v44 = splat(v9 as u32);
					break 'b6;
				}
			}
			v45 = bsl_r(v29, splat(0u32 as u32), v44);
			v34 = v45;
			break 'b5;
		} else {
			v32 = ieadc42facabe0f04(cx, fp.wrapping_add(0), v1, v11, a1);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85f7c06715d1d187(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v27: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v27 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			v21 = add_r(splat(v14 as u32), mul_r(splat(4u32 as u32), a2));
			v24 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = iecf914e8d573a04c(cx, fp.wrapping_add(10240), v2, a0, v24, v16);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i860d320ee1967809(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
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
				v66 = i87057725da760e23(cx, fp.wrapping_add(27136), v58, v64);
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
								v135 = a2.wrapping_add(((v79.wrapping_mul(v47) as u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v138 = (fp as u64).wrapping_add(28672);
								core::ptr::copy((v48 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v140 = (((v135 as u64)) as *const u64).read_unaligned();
								v142 = i69bb0c54529c180e(cx, fp.wrapping_add(35328), v109, v138, ((v140 as u32)));
								v144 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v145 = (v144 as u32);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v42;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v148 as u32)))[first(&v58) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v58, v86, v150);
						if v59 {
							v153 = v79.wrapping_add(1u32);
							if v59 {
								if ((v153 < v45)) {
									v79 = v153;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i863079f1967cd555(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v157: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v194: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v208: u32;
	let mut v211: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u32;
	let mut v225: R<1>;
	let mut v231: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v245: u32;
	let mut v248: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<1>;
	let mut v268: u32;
	let mut v274: u32;
	let mut v275: u64;
	let mut v277: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v282: u32;
	let mut v285: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<1>;
	let mut v305: u32;
	let mut v311: u32;
	let mut v312: u64;
	let mut v314: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v319: u32;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u32;
	let mut v336: R<1>;
	let mut v342: u32;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v356: u32;
	let mut v359: u32;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v371: u32;
	let mut v373: R<1>;
	let mut v379: u32;
	let mut v385: u32;
	let mut v386: u64;
	let mut v388: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u32;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<1>;
	let mut v416: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v425: u32;
	let mut v426: u32;
	let mut v428: u32;
	let mut v430: u32;
	let mut v433: u32;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v442: u32;
	let mut v443: u64;
	let mut v445: u32;
	let mut v447: R<1>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v14, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v14) & 15] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v14, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v63) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(16u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				'b12: {
					v118 = v83.wrapping_add(20u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v126 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v127 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v126);
						v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v130 = 320u32.wrapping_add(v129);
						v132 = (((v127.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v134 = v130.wrapping_sub(v132).checked_div(4u32).unwrap_or(0);
						v137 = v134;
						break 'b12;
					} else {
						v137 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v139 = clt_r(v106, splat(v137 as u32));
					v140 = and_r(v115, v139);
					v141 = any(&v140);
					if v141 {
						v143 = v80.wrapping_add(16u64);
						v144 = (((v143 as u64)) as *const u32).read_unaligned();
						v145 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v140, v65, v144);
						v146 = (((v143 as u64)) as *const u32).read_unaligned();
						v147 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v140, v65, v146);
						v149 = (((v147.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v151 = add_r(splat(v149 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v145 as u64))) as *mut u8, v151, 1, v140, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v157 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v157.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v163 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v164 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v163);
						v166 = (((v164.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v167 = 320u32.wrapping_add(v166);
						v169 = (((v164.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v171 = v167.wrapping_sub(v169).checked_div(4u32).unwrap_or(0);
						v174 = v171;
						break 'b18;
					} else {
						v174 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v176 = clt_r(v106, splat(v174 as u32));
					v177 = and_r(v115, v176);
					v178 = any(&v177);
					if v178 {
						v180 = v80.wrapping_add(20u64);
						v181 = (((v180 as u64)) as *const u32).read_unaligned();
						v182 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v177, v65, v181);
						v183 = (((v180 as u64)) as *const u32).read_unaligned();
						v184 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v177, v65, v183);
						v186 = (((v184.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v188 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v182 as u64))) as *mut u8, v188, 1, v177, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v194 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v194.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v200 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v201 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = 320u32.wrapping_add(v203);
						v206 = (((v201.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v208 = v204.wrapping_sub(v206).checked_div(4u32).unwrap_or(0);
						v211 = v208;
						break 'b24;
					} else {
						v211 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v213 = clt_r(v106, splat(v211 as u32));
					v214 = and_r(v115, v213);
					v215 = any(&v214);
					if v215 {
						v217 = v80.wrapping_add(24u64);
						v218 = (((v217 as u64)) as *const u32).read_unaligned();
						v219 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v214, v65, v218);
						v220 = (((v217 as u64)) as *const u32).read_unaligned();
						v221 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v214, v65, v220);
						v223 = (((v221.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v225 = add_r(splat(v223 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v219 as u64))) as *mut u8, v225, 1, v214, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v231 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v231.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v237 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v238 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v237);
						v240 = (((v238.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v241 = 320u32.wrapping_add(v240);
						v243 = (((v238.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v245 = v241.wrapping_sub(v243).checked_div(4u32).unwrap_or(0);
						v248 = v245;
						break 'b30;
					} else {
						v248 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v250 = clt_r(v106, splat(v248 as u32));
					v251 = and_r(v115, v250);
					v252 = any(&v251);
					if v252 {
						v254 = v80.wrapping_add(28u64);
						v255 = (((v254 as u64)) as *const u32).read_unaligned();
						v256 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v251, v65, v255);
						v257 = (((v254 as u64)) as *const u32).read_unaligned();
						v258 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v251, v65, v257);
						v260 = (((v258.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v262 = add_r(splat(v260 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v256 as u64))) as *mut u8, v262, 1, v251, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v268 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v268.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v274 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v275 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v274);
						v277 = (((v275.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v278 = 320u32.wrapping_add(v277);
						v280 = (((v275.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v282 = v278.wrapping_sub(v280).checked_div(4u32).unwrap_or(0);
						v285 = v282;
						break 'b36;
					} else {
						v285 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v287 = clt_r(v106, splat(v285 as u32));
					v288 = and_r(v115, v287);
					v289 = any(&v288);
					if v289 {
						v291 = v80.wrapping_add(32u64);
						v292 = (((v291 as u64)) as *const u32).read_unaligned();
						v293 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v288, v65, v292);
						v294 = (((v291 as u64)) as *const u32).read_unaligned();
						v295 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v288, v65, v294);
						v297 = (((v295.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v299 = add_r(splat(v297 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v293 as u64))) as *mut u8, v299, 1, v288, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v305 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v305.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v311 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v312 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v311);
						v314 = (((v312.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v315 = 320u32.wrapping_add(v314);
						v317 = (((v312.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v319 = v315.wrapping_sub(v317).checked_div(4u32).unwrap_or(0);
						v322 = v319;
						break 'b42;
					} else {
						v322 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v324 = clt_r(v106, splat(v322 as u32));
					v325 = and_r(v115, v324);
					v326 = any(&v325);
					if v326 {
						v328 = v80.wrapping_add(36u64);
						v329 = (((v328 as u64)) as *const u32).read_unaligned();
						v330 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v325, v65, v329);
						v331 = (((v328 as u64)) as *const u32).read_unaligned();
						v332 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v325, v65, v331);
						v334 = (((v332.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v336 = add_r(splat(v334 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v330 as u64))) as *mut u8, v336, 1, v325, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v342 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v342.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v348 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v349 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v348);
						v351 = (((v349.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v352 = 320u32.wrapping_add(v351);
						v354 = (((v349.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v356 = v352.wrapping_sub(v354).checked_div(4u32).unwrap_or(0);
						v359 = v356;
						break 'b48;
					} else {
						v359 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v361 = clt_r(v106, splat(v359 as u32));
					v362 = and_r(v115, v361);
					v363 = any(&v362);
					if v363 {
						v365 = v80.wrapping_add(40u64);
						v366 = (((v365 as u64)) as *const u32).read_unaligned();
						v367 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v362, v65, v366);
						v368 = (((v365 as u64)) as *const u32).read_unaligned();
						v369 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v362, v65, v368);
						v371 = (((v369.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v373 = add_r(splat(v371 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v367 as u64))) as *mut u8, v373, 1, v362, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v379 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v379.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v385 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v386 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v385);
						v388 = (((v386.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v389 = 320u32.wrapping_add(v388);
						v391 = (((v386.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v393 = v389.wrapping_sub(v391).checked_div(4u32).unwrap_or(0);
						v396 = v393;
						break 'b54;
					} else {
						v396 = 0u32;
						break 'b54;
					}
				}
				'b57: {
					v398 = clt_r(v106, splat(v396 as u32));
					v399 = and_r(v115, v398);
					v400 = any(&v399);
					if v400 {
						v402 = v80.wrapping_add(44u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v399, v65, v403);
						v405 = (((v402 as u64)) as *const u32).read_unaligned();
						v406 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v399, v65, v405);
						v408 = (((v406.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v410 = add_r(splat(v408 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v404 as u64))) as *mut u8, v410, 1, v399, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v416 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v416.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
						v422 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v423 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v115, v65, v422);
						v425 = (((v423.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v426 = 320u32.wrapping_add(v425);
						v428 = (((v423.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v430 = v426.wrapping_sub(v428).checked_div(4u32).unwrap_or(0);
						v433 = v430;
						break 'b60;
					} else {
						v433 = 0u32;
						break 'b60;
					}
				}
				v435 = clt_r(v106, splat(v433 as u32));
				v436 = and_r(v115, v435);
				v437 = any(&v436);
				if v437 {
					v439 = v80.wrapping_add(48u64);
					v440 = (((v439 as u64)) as *const u32).read_unaligned();
					v441 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v436, v65, v440);
					v442 = (((v439 as u64)) as *const u32).read_unaligned();
					v443 = i69bb0c54529c180e(cx, fp.wrapping_add(20480), v436, v65, v442);
					v445 = (((v443.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v447 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), v106));
					stg_u32_o((0u64.wrapping_add((v441 as u64))) as *mut u8, v447, 1, v436, splat(0u32 as u32));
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

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8656599b8da2fc22(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
								continue 'l3;
							} else {
								v28 = v48;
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
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = ie4ed2f1997a86d48(cx, fp.wrapping_add(0), v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865de75a99c9fd05(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = ia4381e5d4e15e152(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i11e22a0bd05bfe14(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86865a1c4e56b404(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v76: u64;
	let mut v77: i64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v74: R<1>;
	let mut v110: u32;
	let mut v88: R<2>;
	let mut v89: i64;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v86: R<1>;
	let mut v102: R<1>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: u32;
	let mut v172: bool;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v187: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v180: R<2>;
	let mut v184: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i592e00e1714ba5d9(cx, fp.wrapping_add(12800), v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = ica44846f06a6f6fe(cx, fp.wrapping_add(12800), v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b22: {
									v67 = cge_r(v36, v24);
									v68 = v67;
									v69 = bic_r(v32, v68);
									v70 = any(&v69);
									if v70 {
										'b25: {
											v76 = a0.wrapping_add(24u64);
											v77 = (((v76 as u64)) as *const i64).read_unaligned();
											v79 = lt64s(v51, splat64(v77 as u64));
											v80 = and_r(v69, v79);
											v81 = bic_r(v69, v80);
											v82 = any(&v81);
											if v82 {
												v88 = v51;
												v89 = (((v76 as u64)) as *const i64).read_unaligned();
												v91 = sub64(v88, splat64(((v89 as u64)) as u64));
												v93 = lt64(v91, splat64(4096u64 as u64));
												v94 = bic_r(v81, v93);
												v97 = bsl_r(v81, bsl_r(v94, splat(4294967295u32 as u32), (lo::<1, 2>(v91))), splat(4294967295u32 as u32));
												v100 = v97;
												break 'b25;
											} else {
												v100 = splat(4294967295u32 as u32);
												break 'b25;
											}
										}
										v102 = bsl_r(v69, cne_r(v100, splat(4294967295u32 as u32)), v67);
										v85 = v102;
										break 'b22;
									} else {
										v85 = v67;
										break 'b22;
									}
								}
								v86 = bsl_r(v32, v85, splat(if v55 { u32::MAX } else { 0 }));
								v73 = v86;
								break 'b18;
							} else {
								v73 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v74 = bsl_r(v32, v73, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v74;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = i8121e14c9dd2c269(cx, fp.wrapping_add(12800), v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v63 = ceq_r(a3, splat(0u32 as u32));
					v64 = and_r(v32, v63);
					v65 = any(&v64);
					if v65 {
						(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b32: {
					v110 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v110 != 0u32)) {
						'b30: {
							if v44 {
								v118 = i5f9d6d4cfb3a9407(cx, fp.wrapping_add(12800), v42, a0, v51);
								v121 = v118;
								break 'b30;
							} else {
								v121 = splat64(v21 as u64);
								break 'b30;
							}
						}
						v122 = bsl_w(v43, splat64(0u64 as u64), v121);
						v125 = i5c351b337da47a6e(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(and_r(v122, splat64(65535u64 as u64)))), a3, a4, a5);
						v128 = i5c351b337da47a6e(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(shr64(v122, (16u64 as u32) % 64))), a3, a4, a5);
						v130 = eq64(v122, splat64(1u64 as u64));
						v131 = bic_r(v32, v130);
						v133 = i5c351b337da47a6e(cx, fp.wrapping_add(12800), v32, bsl_r(v131, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v65 {
							v135 = sub_r(v24, splat(v27 as u32));
							v137 = clt_r(v135, splat(a4 as u32));
							v138 = bic_r(v64, v137);
							v140 = cat_w(bsl_r(v138, splat(a4 as u32), v135), R([vdupq_n_u32(0); 1]));
							v141 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v141 as u64), v140))[last(&v64)] as u64));
							if ((v39 == 1u32)) {
								v147 = a0.wrapping_add(40u64);
								v148 = (v125 as u64);
								v151 = v148.wrapping_add((((v128 as u64)).wrapping_shl(16u64 as u32)));
								v152 = (((v147 as u64)) as *const u64).read_unaligned();
								(((v147 as u64)) as *mut u64).write_unaligned(v152.wrapping_add(v151));
								v155 = a0.wrapping_add(32u64);
								v156 = (v133 as u64);
								v157 = (((v155 as u64)) as *const u64).read_unaligned();
								(((v155 as u64)) as *mut u64).write_unaligned(v157.wrapping_add(v156));
								break 'b32;
							} else {
								break 'b32;
							}
						} else {
							break 'b32;
						}
					} else {
						if v65 {
							v164 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v165 = bic_r(v64, v164);
							v167 = bsl_r(v165, splat(v27.wrapping_add(a4) as u32), v24);
							(v170, v171) = (v64, v27);
							'l31: loop {
								v172 = any(&v170);
								if v172 {
									v175 = clt_r(splat(v171 as u32), v167);
									v176 = and_r(v170, v175);
									v177 = any(&v176);
									if v177 {
										v180 = ica44846f06a6f6fe(cx, fp.wrapping_add(22528), v176, a1, splat(v171 as u32), splat(a2 as u32));
										i8e66d44501005561(cx, fp.wrapping_add(22528), v176, a0, v180, 1u64);
										if v177 {
											v184 = v171.wrapping_add(1u32);
											(v170, v171) = (v176, v184);
											continue 'l31;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					}
				}
				if v33 {
					v187 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v187);
					continue 'l1;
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

/// `ch_pv_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86b83b5e442ad377(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	'b3: {
		v3 = k;
		v10 = i669ded550f4512cc(cx, fp.wrapping_add(10752), v3, a0, a1, a2, a3, a4, a5);
		v11 = i27c427a2f986e403(cx, fp.wrapping_add(10752), v3, a0, a1, a2, a3, a4, a5, v10);
		v13 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v15 = ne64(v11, splat64(((v13 as i64)) as u64));
		v16 = v15;
		v17 = and_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v21 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v24 = bsl_r(v17, ne64(v11, splat64(((v21 as i64)) as u64)), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v33 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v36 = bsl_r(v29, ne64(v11, splat64(((v33 as i64)) as u64)), v27);
			v39 = v36;
			break 'b6;
		} else {
			v39 = v27;
			break 'b6;
		}
	}
	return v39;
}

