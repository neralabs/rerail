//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ef6d3de662f371b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v84: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v153: u32;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v113: bool;
	let mut v299: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v168: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v108: R<1>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v171: i64;
	let mut v174: i32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v308: R<1>;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v323: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v184: u32;
	let mut v196: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v149: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v198: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v242: R<1>;
	let mut v349: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v250: bool;
	let mut v235: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v268: R<1>;
	let mut v273: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			v61 = (((v40 & ((!7u32)))) as i64);
			v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			(v82, v83) = (v6, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v84 = any(&v82);
					if v84 {
						'b15: {
							v86 = clt_r(v83, splat(v44 as u32));
							v87 = v86;
							v88 = and_r(v82, v87);
							v89 = any(&v88);
							if v89 {
								v93 = add_r(splat(v68 as u32), mul_r(splat(8u32 as u32), v83));
								v96 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v88, v93), 1);
								v97 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v88, splat64(a0 as u64), 0u32);
								v99 = bsl_r(v88, lt64s(v96, v97), v86);
								v102 = v99;
								break 'b15;
							} else {
								v102 = v86;
								break 'b15;
							}
						}
						v103 = v102;
						v104 = and_r(v82, v103);
						v105 = any(&v104);
						if v105 {
							v108 = bsl_r(v104, add_r(v83, splat(1u32 as u32)), v83);
							(v82, v83) = (v104, v108);
							continue 'l3;
						} else {
							(v111, v112) = (v6, v83);
							break 'b11;
						}
					} else {
						(v111, v112) = (v6, v83);
						break 'b11;
					}
				}
				'l11: loop {
					'b26: {
						v113 = any(&v111);
						if v113 {
							'b32: {
								v127 = clt_r(v112, splat(v44 as u32));
								v128 = v127;
								v129 = and_r(v111, v128);
								v130 = any(&v129);
								if v130 {
									v134 = add_r(splat(v68 as u32), mul_r(splat(8u32 as u32), v112));
									v137 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v129, v134), 1);
									v138 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v129, splat64(a0 as u64), 0u32);
									v140 = bsl_r(v129, eq64(v137, v138), v127);
									v143 = v140;
									break 'b32;
								} else {
									v143 = v127;
									break 'b32;
								}
							}
							v144 = v143;
							v145 = and_r(v111, v144);
							v146 = any(&v145);
							if v146 {
								v149 = bsl_r(v145, add_r(v112, splat(1u32 as u32)), v112);
								(v111, v112) = (v145, v149);
								continue 'l11;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					v116 = cgt_r(v83, splat(0u32 as u32));
					v117 = bic_r(v6, v116);
					v120 = mul_r(bsl_r(v117, splat(0u32 as u32), sub_r(v83, splat(1u32 as u32))), splat(64u32 as u32));
					v121 = mul_r(v112, splat(64u32 as u32));
					v123 = clt_r(v121, splat(v39 as u32));
					v124 = bic_r(v6, v123);
					v125 = bsl_r(v124, splat(v39 as u32), v121);
					(v71, v72) = (v125, v120);
					break 'b4;
				}
			}
		} else {
			(v71, v72) = (splat(v39 as u32), splat(0u32 as u32));
			break 'b4;
		}
	}
	'b14: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v34.wrapping_add(72u32);
		v79 = (((v29.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			v153 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v153 >= v74)) {
				'b28: {
					if ((0u32 < v74)) {
						(v160, v161) = (splat64(2685821657736338717u64 as u64), 0u32);
						'l27: loop {
							v162 = icc4ee23d76e44afd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, splat64(a0 as u64), v161);
							v165 = mul64(eor_r(v160, v162), splat64(15485907386658061715u64 as u64));
							v166 = any(&v6);
							if v166 {
								v184 = v161.wrapping_add(1u32);
								if v166 {
									if ((v184 < v74)) {
										(v160, v161) = (v165, v184);
										continue 'l27;
									} else {
										v168 = v165;
										break 'b28;
									}
								} else {
									v168 = v165;
									break 'b28;
								}
							} else {
								v168 = v165;
								break 'b28;
							}
						}
					} else {
						v168 = splat64(2685821657736338717u64 as u64);
						break 'b28;
					}
				}
				v171 = (((v75 & ((!0u32)))) as i64);
				v174 = (((v29.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
				v178 = (v171.wrapping_add((((v174 as i64)).wrapping_mul((1i64 as i64)))) as u32);
				v180 = lo::<1, 2>(shr64(v168, (56u64 as u32) % 64));
				(v192, v193, v194, v195) = (v6, v72, v71, v12);
				'l35: loop {
					'b51: {
						v196 = any(&v192);
						if v196 {
							v205 = clt_r(v193, v71);
							v206 = and_r(v192, v205);
							v207 = any(&v206);
							if v207 {
								'b59: {
									v210 = add_r(splat(v178 as u32), v193);
									v213 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v206, v210), 1);
									v215 = ceq_r(v213, v180);
									v216 = v215;
									v217 = and_r(v206, v216);
									v218 = any(&v217);
									if v218 {
										v221 = i735464250e0f626a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v217, splat64(a0 as u64), v193, splat(v74 as u32));
										v223 = bsl_r(v217, ceq_r(v221, splat((0i64 as i32) as u32)), v215);
										v226 = v223;
										break 'b59;
									} else {
										v226 = v215;
										break 'b59;
									}
								}
								v227 = v226;
								v228 = and_r(v206, v227);
								v229 = bsl_r(v228, v193, v194);
								v230 = orr_r(v195, v228);
								v231 = bic_r(v206, v230);
								v232 = any(&v231);
								if v232 {
									v235 = bsl_r(v231, add_r(v193, splat(1u32 as u32)), v193);
									(v192, v193, v194, v195) = (v231, v235, v229, v230);
									continue 'l35;
								} else {
									v198 = v229;
									break 'b51;
								}
							} else {
								v198 = v194;
								break 'b51;
							}
						} else {
							v198 = v194;
							break 'b51;
						}
					}
					'b61: {
						v200 = clt_r(v198, v71);
						v201 = and_r(v6, v200);
						v202 = any(&v201);
						if v202 {
							v238 = add_r(v198, splat(1u32 as u32));
							v239 = bsl_r(v201, v238, v198);
							(v248, v249) = (v201, v239);
							'l60: loop {
								'b68: {
									v250 = any(&v248);
									if v250 {
										v252 = clt_r(v249, v71);
										v253 = v252;
										v254 = and_r(v248, v253);
										v255 = add_r(splat(v178 as u32), v249);
										v258 = ld_u8(base_on(&v254, 0u64.wrapping_add((v29 as u64))), ix_on(v254, v255), 1);
										v262 = and_r(v252, ceq_r(v258, v180));
										v263 = and_r(v248, v262);
										v264 = any(&v263);
										if v264 {
											v268 = bsl_r(v263, add_r(v249, splat(1u32 as u32)), v249);
											(v248, v249) = (v263, v268);
											continue 'l60;
										} else {
											(v271, v272) = (v201, v249);
											break 'b68;
										}
									} else {
										(v271, v272) = (v201, v249);
										break 'b68;
									}
								}
								'l68: loop {
									v273 = any(&v271);
									if v273 {
										'b73: {
											v275 = cgt_r(v272, v238);
											v276 = v275;
											v277 = and_r(v271, v276);
											v278 = any(&v277);
											if v278 {
												v282 = i735464250e0f626a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v277, splat64(a0 as u64), sub_r(v272, splat(1u32 as u32)), splat(v74 as u32));
												v284 = bsl_r(v277, cne_r(v282, splat((0i64 as i32) as u32)), v275);
												v287 = v284;
												break 'b73;
											} else {
												v287 = v275;
												break 'b73;
											}
										}
										v288 = v287;
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = bsl_r(v289, sub_r(v272, splat(1u32 as u32)), v272);
											(v271, v272) = (v289, v293);
											continue 'l68;
										} else {
											v242 = v272;
											break 'b61;
										}
									} else {
										v242 = v272;
										break 'b61;
									}
								}
							}
						} else {
							v242 = v198;
							break 'b61;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v198)[last(&v6)] as u32));
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v242)[last(&v6)] as u32));
					return ;
				}
			} else {
				(v296, v297, v298) = (v6, v72, v71);
				break 'b14;
			}
		} else {
			(v296, v297, v298) = (v6, v72, v71);
			break 'b14;
		}
	}
	'l14: loop {
		'b31: {
			v299 = any(&v296);
			if v299 {
				v302 = clt_r(v297, v298);
				v303 = and_r(v296, v302);
				v304 = any(&v303);
				if v304 {
					v308 = R(core::array::from_fn(|r| vshlq_u32(add_r(v297, v298).0[r], vdupq_n_s32(-1))));
					v310 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
					v311 = i735464250e0f626a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v303, splat64(a0 as u64), v308, splat(v310 as u32));
					v313 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v314 = and_r(v303, v313);
					v315 = bic_r(v303, v313);
					v317 = bsl_r(v314, add_r(v308, splat(1u32 as u32)), v297);
					v318 = bsl_r(v315, v308, v298);
					(v296, v297, v298) = (v303, v317, v318);
					continue 'l14;
				} else {
					(v321, v322) = (v6, v297);
					break 'b31;
				}
			} else {
				(v321, v322) = (v6, v297);
				break 'b31;
			}
		}
		'l31: loop {
			'b46: {
				v323 = any(&v321);
				if v323 {
					'b52: {
						v330 = clt_r(v322, splat(v39 as u32));
						v331 = v330;
						v332 = and_r(v321, v331);
						v333 = any(&v332);
						if v333 {
							v337 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v338 = i735464250e0f626a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v332, splat64(a0 as u64), v322, splat(v337 as u32));
							v340 = bsl_r(v332, ceq_r(v338, splat((0i64 as i32) as u32)), v330);
							v343 = v340;
							break 'b52;
						} else {
							v343 = v330;
							break 'b52;
						}
					}
					v344 = v343;
					v345 = and_r(v321, v344);
					v346 = any(&v345);
					if v346 {
						v349 = bsl_r(v345, add_r(v322, splat(1u32 as u32)), v322);
						(v321, v322) = (v345, v349);
						continue 'l31;
					} else {
						break 'b46;
					}
				} else {
					break 'b46;
				}
			}
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v297)[last(&v6)] as u32));
			(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v322)[last(&v6)] as u32));
			return ;
		}
	}
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f02a91a15304578(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i0d6e528dac847f92(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, splat(0u32 as u32), v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(v19, a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 2u32);
					v34 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 3u32);
					v35 = i6c4a588a488112e6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v40 = bsl_r(v29, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20) = (v29, v40, v36);
						continue 'l1;
					} else {
						v23 = v36;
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

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f27997240161387(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v121: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = ic4ce09ef4e4ca123(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i92bee7c33b05e47d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f280abd28f31c54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i94e85cfbd20f8f98(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, a9);
			v56 = i2315e42f8a9669de(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = ic23145bc93a8669e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f52e039361ba16b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i470d10c2c006e1a3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6780b65077b743(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i634851242ba4dc53(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6aed9be151469c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v41: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v104: bool;
	let mut v93: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v134: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	'b3: {
		v2 = k;
		v24 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v24.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v30 == 0u32)) {
			v41 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v34 = i20b5fdd10db8c4f9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v28, a1);
			v36 = 328u32.wrapping_add(4u32.wrapping_mul(v30));
			v39 = (((v26.wrapping_add(((v36 as u64))) as u64)) as *const u32).read_unaligned();
			(v43, v44, v45) = (v2, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l4: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v55 = clt_r(v44, splat(v39 as u32));
						v58 = and_r(v55, ceq_r(v45, splat(4294967295u32 as u32)));
						v59 = and_r(v43, v58);
						v60 = any(&v59);
						if v60 {
							'b14: {
								v63 = v36.wrapping_add(4u32);
								v64 = mul_r(splat(5u32 as u32), v44);
								v67 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(0u32 as u32))));
								v70 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v67), 1);
								v71 = ceq_r(v70, a2);
								v72 = v71;
								v73 = and_r(v59, v72);
								v74 = any(&v73);
								if v74 {
									v79 = add_r(splat(v63 as u32), mul_r(splat(4u32 as u32), add_r(v64, splat(1u32 as u32))));
									v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v73, v79), 1);
									v84 = bsl_r(v73, ceq_r(v82, v34), v71);
									v87 = v84;
									break 'b14;
								} else {
									v87 = v71;
									break 'b14;
								}
							}
							v88 = v87;
							v89 = and_r(v59, v88);
							v90 = bsl_r(v89, v44, v45);
							if v60 {
								v93 = bsl_r(v59, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45) = (v59, v93, v90);
								continue 'l4;
							} else {
								v48 = v90;
								break 'b9;
							}
						} else {
							v48 = v45;
							break 'b9;
						}
					} else {
						v48 = v45;
						break 'b9;
					}
				}
				v50 = ceq_r(v48, splat(4294967295u32 as u32));
				v51 = and_r(v2, v50);
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					v98 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v101, v102, v103) = (v52, splat(0u32 as u32), v98);
					'l15: loop {
						'b22: {
							v104 = any(&v101);
							if v104 {
								v136 = add_r(a1, splat(8u32 as u32));
								v139 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v101, v136), 1);
								v141 = clt_r(v102, v139);
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									'b25: {
										v149 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v102.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v150 = and_r(v142, v149);
										v151 = any(&v150);
										if v151 {
											v158 = i8431cee43ff8cea3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v150, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v102)))));
											v159 = v158;
											v163 = bsl_r(v150, mul_r(eor_r(v103, (lo::<1, 2>(v159))), splat(2246822519u32 as u32)), v103);
											v168 = bsl_r(v150, mul_r(eor_r(v163, (lo::<1, 2>(shr64(v159, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v103);
											v171 = v168;
											break 'b25;
										} else {
											v171 = v103;
											break 'b25;
										}
									}
									v172 = bic_r(v142, v51);
									v173 = any(&v172);
									if v173 {
										v176 = bsl_r(v172, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103) = (v172, v176, v171);
										continue 'l15;
									} else {
										v106 = v171;
										break 'b22;
									}
								} else {
									v106 = v103;
									break 'b22;
								}
							} else {
								v106 = v103;
								break 'b22;
							}
						}
						v108 = eor_r(v106, R(core::array::from_fn(|r| vshlq_u32(v106.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v109 = v36.wrapping_add(4u32);
						v110 = mul_r(splat(5u32 as u32), v48);
						v113 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(4u32 as u32))));
						v116 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v113), 1);
						(((a3 as u64)) as *mut u32).write_unaligned((words1(v116)[last(&v52)] as u32));
						v120 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(3u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v120), 1);
						v126 = add_r(splat(v109 as u32), mul_r(splat(4u32 as u32), add_r(v110, splat(2u32 as u32))));
						v129 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v52, v126), 1);
						v134 = bsl_r(v52, add_r(v123, mul_r(splat(4u32 as u32), and_r(v108, sub_r(v129, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v41 = v134;
						break 'b3;
					}
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b3;
				}
			}
		}
	}
	return v41;
}

/// `ch_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6fbe47bd1ea936(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: bool;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v55: bool;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v75: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v63: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v93: u32;
	let mut v98: u32;
	let mut v102: u32;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v106: bool;
	let mut v129: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v116: bool;
	let mut v117: R<1>;
	let mut v120: u32;
	let mut v125: bool;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v18 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43, v44) = (v2, 0u32, v13, v7, false);
					'l9: loop {
						'b13: {
							v46 = 1200u32.wrapping_add(16u32.wrapping_mul(v41));
							v50 = (((base_on(&v40, (a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v51 = (v50 == 0u32);
							if v51 {
								v70 = (((base_on(&v40, (a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v72 = if any(&v40) { ((v70 > 0u32)) } else { v51 };
								v75 = v72;
								break 'b13;
							} else {
								v75 = v51;
								break 'b13;
							}
						}
						'b16: {
							if ((!v75)) {
								(v61, v62, v63) = (v43, v42, v44);
								break 'b16;
							} else {
								v81 = (((base_on(&v40, (a0.wrapping_add(((v46 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v86 = (((base_on(&v40, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v90 = (((base_on(&v40, (a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v93 = (((base_on(&v40, (a0.wrapping_add(((v18 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v98 = (((base_on(&v40, (a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v93)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v102 = (((base_on(&v40, (a0.wrapping_add(((v98.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v90 != v102)) {
									(v61, v62, v63) = (v43, v42, v44);
									break 'b16;
								} else {
									v106 = any(&v40);
									if v106 {
										v110 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
										v111 = (((v110 as u64)) as *const u32).read_unaligned();
										if ((((v111 & 2u32)) != 0u32)) {
											v116 = if any(&v40) { false } else { v42 };
											v117 = orr_r(v43, v40);
											(v61, v62, v63) = (v117, v116, v44);
											break 'b16;
										} else {
											if v106 {
												v120 = (((v110 as u64)) as *const u32).read_unaligned();
												if ((((v120 & 1u32)) != 0u32)) {
													v125 = if any(&v40) { true } else { v44 };
													(v61, v62, v63) = (v43, v42, v125);
													break 'b16;
												} else {
													(v61, v62, v63) = (v43, v42, v44);
													break 'b16;
												}
											} else {
												(v61, v62, v63) = (v43, v42, v44);
												break 'b16;
											}
										}
									} else {
										(v61, v62, v63) = (v43, v42, v44);
										break 'b16;
									}
								}
							}
						}
						v64 = bic_r(v40, v61);
						v65 = any(&v64);
						if v65 {
							v129 = if any(&v64) { v41.wrapping_add(1u32) } else { v41 };
							if v65 {
								if ((v129 < a1)) {
									(v40, v41, v42, v43, v44) = (v64, v129, v62, v61, v63);
									continue 'l9;
								} else {
									(v53, v54, v55) = (v61, v63, v62);
									break 'b10;
								}
							} else {
								(v53, v54, v55) = (v61, v63, v62);
								break 'b10;
							}
						} else {
							(v53, v54, v55) = (v61, v63, v62);
							break 'b10;
						}
					}
				} else {
					(v53, v54, v55) = (v7, false, v13);
					break 'b10;
				}
			}
			v56 = bic_r(v2, v53);
			v57 = if any(&v56) { v54 } else { v55 };
			v38 = v57;
			break 'b6;
		}
	}
	return v38;
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fd7397d4231b104(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(1u32 as u32));
			v19 = and_r(v0, v18);
			v20 = bic_r(v0, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = ceq_r(a1, splat(2u32 as u32));
					v29 = and_r(v20, v28);
					v30 = any(&v29);
					if v30 {
						v33 = add64(a0, splat64(8u64 as u64));
						v34 = lda_u64(v33, v29);
						v35 = add64(a0, splat64(32u64 as u64));
						v36 = lda_u64(v33, v29);
						v37 = i96434056b4bffcba(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v29, v34, v35, v36, a2);
						v38 = bsl_r(v29, v37, a2);
						v39 = orr_r(v19, v29);
						(v42, v43) = (v39, v38);
						break 'b8;
					} else {
						(v42, v43) = (v19, a2);
						break 'b8;
					}
				}
				v44 = bic_r(v20, v42);
				v46 = ceq_r(a1, splat(3u32 as u32));
				v47 = and_r(v44, v46);
				v48 = bsl_r(v47, splat(0u32 as u32), v43);
				v49 = orr_r(v42, v47);
				v50 = bic_r(v44, v49);
				v51 = bsl_r(v50, splat(4294967295u32 as u32), v48);
				v25 = v51;
				break 'b5;
			} else {
				v25 = a2;
				break 'b5;
			}
		} else {
			v23 = i1a6f3522d4a1ef4a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i502144a1eb5c02cb(cx: Cx) {
	let mut v7: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<1>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<1>;
	let mut v181: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v183: R<1>;
	let mut v195: u32;
	let mut v197: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: u32;
	let mut v187: bool;
	let mut v207: R<1>;
	let mut v210: u32;
	let mut v217: u32;
	let mut v212: u32;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v256: u64;
	let mut v257: R<1>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v263: u32;
	let mut v231: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v269: u32;
	let mut v270: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v253: R<1>;
	let mut v279: u32;
	let mut v281: R<1>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v295: R<2>;
	let mut v333: R<1>;
	let mut v334: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: u32;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v322: R<2>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v453: u32;
	let mut v455: R<1>;
	let mut v458: R<2>;
	let mut v459: u32;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: u64;
	let mut v463: i64;
	let mut v465: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v470: u32;
	let mut v471: u32;
	let mut v472: u32;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v434: u32;
	let mut v409: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v418: R<2>;
	let mut v422: u32;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v425: u32;
	let mut v426: u32;
	let mut v429: u64;
	let mut v430: u32;
	let mut v432: u32;
	let mut v445: u32;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v48 = 0u32;
		v53 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v8, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v93 = (cx.fp as u64 + 216576);
	{ let f = [(v93 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v13, v11, v96);
			v104 = v9.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v10.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v12.wrapping_add(v113);
			v115 = v13.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v41.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words1(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b26: {
					v142 = (words1(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b26;
					} else {
						v158 = 0u32;
						break 'b26;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			v162 = (cx.fp as u64 + 29184);
			{ let f = [(v107 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v162 as u64) as *mut u8, 16); }
			v165 = (((v104.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v90, v165);
			v168 = (((v104.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, v90, v168);
			v170 = (((v162 as u64)) as *const u64).read_unaligned();
			v171 = (v170 as u32);
			v172 = fla(cx.fp as u64 + 30208, 5200);
			v173 = i94c9e779a68a9197(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v7, splat64(v90 as u64), v171, v172);
			v175 = (((v166.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v176 = (v175 as u32);
			(v178, v179, v180) = (v7, v88, splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v181 = any(&v178);
					if v181 {
						v190 = clt_r(v179, splat(v176 as u32));
						v191 = and_r(v178, v190);
						v192 = any(&v191);
						if v192 {
							v195 = (words1(v173)[first(&v191)] as u32);
							v197 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v179));
							v200 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v191, v197), 1);
							v201 = ic242d795c6467f29(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v191, v172, v195, v200, 0u64, splat(0u32 as u32), (0i64 as i32));
							v203 = bsl_r(v191, add_r(v180, v201), v180);
							if v192 {
								v207 = bsl_r(v191, add_r(v179, splat(v89 as u32)), v179);
								(v178, v179, v180) = (v191, v207, v203);
								continue 'l25;
							} else {
								v183 = v203;
								break 'b31;
							}
						} else {
							v183 = v180;
							break 'b31;
						}
					} else {
						v183 = v180;
						break 'b31;
					}
				}
				'b36: {
					v184 = and_r(v88, splat(15));
					v185 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-4))));
					v186 = v89.checked_div(16u32).unwrap_or(0);
					v187 = (v186 <= 1u32);
					if v187 {
						v210 = { let v = words1(v183); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v217 = v210;
						break 'b36;
					} else {
						'b41: {
							v212 = { let v = words1(v183); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v214 = ceq_r(v184, splat(0u32 as u32));
							v215 = any(&v214);
							if v215 {
								{ let i = words1(v185); stj_u32(v214, splat(v212 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v226 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
						(v229, v230) = (v7, v184);
						'l43: loop {
							'b52: {
								v231 = any(&v229);
								if v231 {
									v238 = clt_r(v230, splat(v186 as u32));
									v239 = and_r(v229, v238);
									v240 = any(&v239);
									if v240 {
										v246 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v239, v230), 4);
										v247 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stj_u32(v239, add_r(v247, v246), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v240 {
											v253 = bsl_r(v239, add_r(v230, splat(16u32 as u32)), v230);
											(v229, v230) = (v239, v253);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v233 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
							v234 = { let v = words1(v233); let b = bits(&v7); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v217 = v234;
							break 'b36;
						}
					}
				}
				'b42: {
					if v119 {
						v256 = v42.wrapping_add(0u64);
						v257 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v118, v169, v217);
						(((v256 as u64)) as *mut u32).write_unaligned((words1(v257)[last(&v118)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v263 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v263 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v176)) {
						(v269, v270) = (0u32, 0u32);
						'l53: loop {
							'b58: {
								v271 = add_r(splat(v269 as u32), v88);
								v273 = clt_r(v271, splat(v176 as u32));
								v274 = bic_r(v7, v273);
								v275 = any(&v273);
								if v275 {
									v279 = (words1(v173)[first(&v273)] as u32);
									v281 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v271));
									v284 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v273, v281), 1);
									v285 = ic242d795c6467f29(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v273, v172, v279, v284, 0u64, splat(0u32 as u32), (0i64 as i32));
									v288 = v285;
									break 'b58;
								} else {
									v288 = splat(v48 as u32);
									break 'b58;
								}
							}
							'b67: {
								v289 = bsl_r(v274, splat(0u32 as u32), v288);
								v290 = fla(cx.fp as u64 + 198656, 8);
								if v187 {
									v292 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
									(v297, v298) = (v289, 1u32);
									'l61: loop {
										v299 = { let v = words1(v297); let l = words1(splat(v298 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v300 = iota(cx.lid0 % 32);
										v302 = cge_r(v300, splat(v298 as u32));
										v303 = bic_r(v7, v302);
										v304 = bsl_r(v303, v297, v299);
										v306 = cge_r(v184, splat(v298 as u32));
										v308 = bsl_r(v306, add_r(v297, v304), v297);
										v309 = v298.wrapping_shl(1u32 as u32);
										if ((v309 < 16u32)) {
											(v297, v298) = (v308, v309);
											continue 'l61;
										} else {
											v313 = { let v = words1(v308); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v313; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
											v315 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words1(iota(0)); stjf_u32(sub_r(v308, v289), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v318 = fla(cx.fp as u64 + 201476, 8);
											v319 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
											v320 = (((cx.fp as u64 + 201728).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words1(iota(0)); stjf_u32(splat(v320 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v322 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v7, 8);
											break 'b67;
										}
									}
								} else {
									v295 = fla(cx.fp as u64 + 201728, 4);
									(v333, v334) = (v289, 1u32);
									'l62: loop {
										v335 = { let v = words1(v333); let l = words1(splat(v334 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
										v336 = iota(cx.lid0 % 32);
										v338 = cge_r(v336, splat(v334 as u32));
										v339 = bic_r(v7, v338);
										v340 = bsl_r(v339, v333, v335);
										v342 = cge_r(v184, splat(v334 as u32));
										v344 = bsl_r(v342, add_r(v333, v340), v333);
										v345 = v334.wrapping_shl(1u32 as u32);
										if ((v345 < 16u32)) {
											(v333, v334) = (v344, v345);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<1> = v344; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(16 * r), v.0[r]); } }
												v351 = ceq_r(v184, splat(15u32 as u32));
												v352 = any(&v351);
												if v352 {
													v356 = add64(splat64(v41 as u64), mul64(cat_w(v185, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v357 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(v185); stj_u32(v351, v357, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v186 <= 16u32)) {
													v365 = clt_r(v184, splat(v186 as u32));
													v366 = bic_r(v7, v365);
													v370 = ld_u32(base_on(&v365, 0u64.wrapping_add((v41 as u64))), ix_on(v365, v184), 4);
													v371 = bsl_r(v366, splat(0u32 as u32), v370);
													(v379, v380) = (v371, 1u32);
													'l78: loop {
														v381 = { let v = words1(v379); let l = words1(splat(v380 as u32)); let b = bits(&v7); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v383 = cge_r(v336, splat(v380 as u32));
														v384 = bic_r(v7, v383);
														v385 = bsl_r(v384, v379, v381);
														v387 = cge_r(v184, splat(v380 as u32));
														v389 = bsl_r(v387, add_r(v379, v385), v379);
														v390 = v380.wrapping_shl(1u32 as u32);
														if ((v390 < 16u32)) {
															(v379, v380) = (v389, v390);
															continue 'l78;
														} else {
															v394 = fla(cx.fp as u64 + 201472, 8);
															v395 = sub_r(v389, v371);
															v397 = { let v = words1(v395); let l = words1(and_r(v185, splat(15u32 as u32))); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v398 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v397, v398), v289), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v402 = fla(cx.fp as u64 + 201476, 8);
															v403 = { let v = words1(v389); let l = words1(splat(15u32 as u32)); let b = bits(&v7); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															{ let i = words1(iota(0)); stjf_u32(v403, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v119 {
															'b89: {
																if v119 {
																	if ((0u32 < v186)) {
																		(v425, v426) = (0u32, 0u32);
																		'l90: loop {
																			v429 = v41.wrapping_add((((v425 as u64)).wrapping_mul(4u64)));
																			v430 = (((v429 as u64)) as *const u32).read_unaligned();
																			(((v429 as u64)) as *mut u32).write_unaligned(v426);
																			v432 = v426.wrapping_add(v430);
																			if v119 {
																				v445 = v425.wrapping_add(1u32);
																				if v119 {
																					if ((v445 < v186)) {
																						(v425, v426) = (v445, v432);
																						continue 'l90;
																					} else {
																						v434 = v432;
																						break 'b89;
																					}
																				} else {
																					v434 = v432;
																					break 'b89;
																				}
																			} else {
																				v434 = v432;
																				break 'b89;
																			}
																		}
																	} else {
																		v434 = 0u32;
																		break 'b89;
																	}
																} else {
																	v434 = 0u32;
																	break 'b89;
																}
															}
															(((v41.wrapping_add((((v186 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v434);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v409 = fla(cx.fp as u64 + 201472, 8);
													v413 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v185, 4);
													v414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v413, v414), v289), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v418 = fla(cx.fp as u64 + 201476, 8);
													v422 = (((v41.wrapping_add((((v186 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v422 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													break 'b86;
												}
											}
											v375 = fla(cx.fp as u64 + 201472, 8);
											v376 = fla(cx.fp as u64 + 202752, 8);
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v7, 8);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v325 = fla(cx.fp as u64 + 202752, 8);
								v326 = fla(cx.fp as u64 + 198912, 8);
								cpy(at((cx.fp as u64 + 198912), iota(0), 8), at((cx.fp as u64 + 202752), iota(0), 8), &v7, 8);
								cpy(at((cx.fp as u64 + 198656), iota(0), 8), at((cx.fp as u64 + 198912), iota(0), 8), &v7, 8);
								v330 = cne_r(v289, splat(0u32 as u32));
								v331 = any(&v330);
								if v331 {
									v453 = (words1(v173)[first(&v330)] as u32);
									v455 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v271));
									v458 = ld_u64((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v330, v455), 1);
									v459 = v263.wrapping_add(v270);
									v460 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v461 = add_r(splat(v459 as u32), v460);
									v462 = (cx.fp as u64 + 29192);
									v463 = (((v462 as u64)) as *const i64).read_unaligned();
									v465 = ic242d795c6467f29(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v330, v172, v453, v458, v169, v461, ((v463 as i32)));
									break 'b73;
								} else {
									break 'b73;
								}
							}
							v468 = fla(cx.fp as u64 + 198660, 8);
							v469 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v470 = (((cx.fp as u64 + 198660).wrapping_add(first(&v7) as u64 * 8)) as *const u32).read_unaligned();
							v471 = v270.wrapping_add(v470);
							v472 = v269.wrapping_add(v89);
							if ((v472 < v176)) {
								(v269, v270) = (v472, v471);
								continue 'l53;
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
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i507e8c7252264f09(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = and_r(a3, splat(if ((v9 == 0u32)) { u32::MAX } else { 0 }));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = i425712481b24ca4d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v15, a0, add_r(splat(v11 as u32), a2), 0u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v23);
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i508a19a151df95ba(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v47 = bsl_r(v25, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18) = (v25, v47, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50b13ff54919098f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, add64(a0, splat64(((((623u32 & v9)) as u64)) as u64)), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words1(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpy(at((cx.fp as u64 + 3072), iota(0), 64), at((cx.fp as u64 + 512), iota(0), 64), &v1, 64);
	return ;
}

