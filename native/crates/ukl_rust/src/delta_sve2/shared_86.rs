//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `phase_enc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifd1c8fc79edf5bc6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v20: i64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: u64;
	let mut v66: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v152: R<4>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v161: R<4>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: i64;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v254: R<4>;
	let mut v259: R<4>;
	let mut v264: R<4>;
	let mut v269: R<4>;
	let mut v274: R<4>;
	let mut v277: R<4>;
	let mut v278: bool;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v386: bool;
	let mut v309: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v388: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v342: u64;
	let mut v343: u64;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v348: u64;
	let mut v349: u64;
	let mut v354: R<4>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: u64;
	let mut v365: R<4>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v374: R<2>;
	v6 = k;
	v20 = 0i64;
	v33 = 0u64;
	v34 = add64(a0, splat64(336u64 as u64));
	v35 = lda_u32(v34, v6);
	v36 = { let w0 = words2(a1); let w1 = words2(v35); let mut _o = [0u32; 8]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v37 = lda_u32(v34, v6);
	v38 = { let w0 = words2(a1); let w1 = words2(v37); let mut _o = [0u32; 8]; let mut _m = bits(&v6); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v39 = add64(a0, splat64(248u64 as u64));
	v41 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v42 = i4ef38ee4e75b3963(cx, fp.wrapping_add(25088), v6, v39, v41, v36);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v50 = lda_u32(add64(a0, splat64(320u64 as u64)), v46);
			v52 = ceq_r(v50, splat(2u32 as u32));
			v53 = bic_r(v46, v52);
			v54 = mul_r(v38, splat(128u32 as u32));
			v56 = bsl_r(v53, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v57 = fla((fp as u64).wrapping_add(12544), 32);
			v58 = (l64(v39)[first(&v46) & 7] as u64);
			v60 = eq64(v39, splat64(v58 as u64));
			v61 = bic_r(v46, v60);
			v62 = any(&v61);
			if v62 {
				v65 = (fp as u64).wrapping_add(12544);
				v66 = (fp as u64).wrapping_add(30208);
				id1b8f7bbbc071395(cx, fp.wrapping_add(25088), v46, v39, v36, splat(0u32 as u32), v56, v65.wrapping_sub(v66));
				break 'b5;
			} else {
				v70 = (fp as u64).wrapping_add(12544);
				v71 = (fp as u64).wrapping_add(30208);
				i68671b16b68f9373(cx, fp.wrapping_add(25088), v46, v58, v36, 0u32, v56, v70.wrapping_sub(v71));
				break 'b5;
			}
		}
		'b8: {
			v76 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v78 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v79 = sub_r(v54, v76);
			v80 = add_r(v79, splat(128u32 as u32));
			v82 = clt_r(v78, v80);
			v83 = bic_r(v46, v82);
			v84 = bsl_r(v83, v80, v78);
			v85 = ceq_r(v42, splat(6u32 as u32));
			v86 = ie0d4d2312fbc6a7b(cx, fp.wrapping_add(25088), v46, a0, v57, splat(0u32 as u32));
			v87 = fla((fp as u64).wrapping_add(36608), 32);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v89 = v85;
			v90 = and_r(v46, v89);
			v91 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v94 = and_r(v85, ceq_r(v91, splat(0u32 as u32)));
			v95 = and_r(v46, v94);
			v96 = bic_r(v46, v94);
			v97 = any(&v95);
			if v97 {
				v99 = fla((fp as u64).wrapping_add(36624), 32);
				v100 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v102 = i8739bd84fea7162e(cx, fp.wrapping_add(38912), v95, a0, add_r(v100, splat(0u32 as u32)), splat(0u32 as u32));
				v105 = v102;
				break 'b8;
			} else {
				v105 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v106 = bsl_w(v96, splat64((0i64 as i64) as u64), v105);
			v107 = sub_r(v78, splat(1u32 as u32));
			v108 = ie0d4d2312fbc6a7b(cx, fp.wrapping_add(25088), v46, a0, v57, v107);
			cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v46, 32);
			v110 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
			v113 = and_r(v85, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v46, v113);
			v115 = bic_r(v46, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((fp as u64).wrapping_add(36624), 32);
				v119 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
				v121 = i8739bd84fea7162e(cx, fp.wrapping_add(38912), v114, a0, add_r(v119, v107), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v79, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v46, v127);
			v129 = bic_r(v46, v127);
			v130 = any(&v128);
			if v130 {
				v133 = ie0d4d2312fbc6a7b(cx, fp.wrapping_add(25088), v128, a0, v57, sub_r(v79, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v79, splat(1u32 as u32));
					cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v128, 32);
					v141 = and_r(v128, v89);
					v142 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
					v145 = and_r(v85, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((fp as u64).wrapping_add(36624), 32);
						v155 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
						v157 = i8739bd84fea7162e(cx, fp.wrapping_add(38912), v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v46, 0u32, splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat64(v33 as u64), splat64(v20 as u64), splat(if false { u32::MAX } else { 0 }));
		'l21: loop {
			v172 = any(&v163);
			if v172 {
				v175 = clt_r(splat(v164 as u32), v42);
				v176 = and_r(v163, v175);
				v177 = any(&v176);
				if v177 {
					v180 = i07b8d762e328d002(cx, fp.wrapping_add(25088), v176, v164, v86, v106);
					v181 = i07b8d762e328d002(cx, fp.wrapping_add(25088), v176, v164, v108, v125);
					v182 = i68a7ca5cbf5abb31(cx, fp.wrapping_add(25088), v176, v180, v181, v78);
					v183 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
					v184 = i07b8d762e328d002(cx, fp.wrapping_add(25088), v176, v164, v137, v152);
					v186 = bsl_w(v176, splat64(((!0u64)) as u64), v165);
					v187 = bsl_w(v176, splat64((9223372036854775807i64 as i64) as u64), v166);
					v188 = fla((fp as u64).wrapping_add(18944), 16);
					v189 = add64(v188, splat64(0u64 as u64));
					stj_u64(v176, v186, |j| (((fp as u64).wrapping_add(18944).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v191 = add64(v188, splat64(8u64 as u64));
					stj_u64(v176, v187, |j| (((fp as u64).wrapping_add(18944).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v193 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v194 = ld_u64(((fp as u64).wrapping_add(18944).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v195 = bsl_w(v176, v193, v167);
					v196 = bsl_w(v176, v194, v168);
					v197 = bsl_w(v176, splat64(0u64 as u64), v165);
					v198 = bsl_w(v176, splat64(v183 as u64), v166);
					v199 = fla((fp as u64).wrapping_add(19968), 16);
					v200 = add64(v199, splat64(0u64 as u64));
					stj_u64(v176, v197, |j| (((fp as u64).wrapping_add(19968).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v202 = add64(v199, splat64(8u64 as u64));
					stj_u64(v176, v198, |j| (((fp as u64).wrapping_add(19968).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
					v204 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
					v205 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
					v206 = bsl_w(v176, v204, v169);
					v207 = bsl_w(v176, v205, v170);
					(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v176, v79, v171, splat64((9223372036854775807i64 as i64) as u64), splat64(v183 as u64), v126, v184, splat(0u32 as u32), v195, v196, v206, v207);
					'l26: loop {
						'b31: {
							v222 = any(&v210);
							if v222 {
								v281 = clt_r(v211, v84);
								v282 = and_r(v210, v281);
								v283 = any(&v282);
								if v283 {
									'b36: {
										v286 = ie0d4d2312fbc6a7b(cx, fp.wrapping_add(25088), v282, a0, v57, v211);
										cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(12544), &v282, 32);
										v288 = and_r(v282, v89);
										v289 = ld_u32(((fp as u64).wrapping_add(36608)) as *const u8, iota(0), 32);
										v292 = and_r(v85, ceq_r(v289, splat(0u32 as u32)));
										v293 = and_r(v282, v292);
										v294 = bic_r(v282, v292);
										v295 = any(&v293);
										if v295 {
											v298 = fla((fp as u64).wrapping_add(36624), 32);
											v299 = ld_u32(((fp as u64).wrapping_add(36624)) as *const u8, iota(0), 32);
											v301 = i8739bd84fea7162e(cx, fp.wrapping_add(38912), v293, a0, add_r(v299, v211), splat(0u32 as u32));
											v304 = v301;
											break 'b36;
										} else {
											v304 = splat64(v20 as u64);
											break 'b36;
										}
									}
									'b42: {
										v305 = bsl_w(v294, splat64((0i64 as i64) as u64), v304);
										v306 = i07b8d762e328d002(cx, fp.wrapping_add(25088), v282, v164, v286, v305);
										if ((v164 == 0u32)) {
											v309 = v286;
											v312 = sub64(v309, v305);
											v313 = eor_r(v286, v305);
											v319 = bsl_r(v282, orr_r(v212, and_r(v85, lt64s(and_r(v313, eor_r(v286, v312)), splat64((0i64 as i64) as u64)))), v212);
											v322 = v319;
											break 'b42;
										} else {
											v322 = v212;
											break 'b42;
										}
									}
									v324 = lt64s(v306, v213);
									v325 = bic_r(v282, v324);
									v327 = bsl_w(v282, bsl_w(v325, v213, v306), v213);
									v329 = lt64s(v214, v306);
									v330 = bic_r(v282, v329);
									v332 = bsl_w(v282, bsl_w(v330, v214, v306), v214);
									v333 = ceq_r(v215, R([vdupq_n_u32(0); 2]));
									v336 = orr_r(v333, ne64(v306, v216));
									v337 = bic_r(v282, v336);
									v340 = bsl_r(v282, add_r(v217, bsl_r(v337, splat(0u32 as u32), splat(1u32 as u32))), v217);
									v341 = bsl_w(v282, v306, v216);
									v342 = (fp as u64).wrapping_add(22528);
									v343 = (fp as u64).wrapping_add(29696);
									ie6d9fb27af137e9d(cx, fp.wrapping_add(25088), v282, v306, v180, v211, v182, v342.wrapping_sub(v343));
									v346 = fla((fp as u64).wrapping_add(22528), 16);
									v347 = fla((fp as u64).wrapping_add(23552), 16);
									v348 = (fp as u64).wrapping_add(23552);
									v349 = (fp as u64).wrapping_add(26624);
									id5ea3d67fd49b567(cx, fp.wrapping_add(25088), v282, v188, v346, v348.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(23552), &v282, 16);
									v354 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v356 = ld_u64(((fp as u64).wrapping_add(23552).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v357 = bsl_w(v282, v354, v218);
									v358 = bsl_w(v282, v356, v219);
									v359 = fla((fp as u64).wrapping_add(24064), 16);
									v360 = (fp as u64).wrapping_add(24064);
									ib1c1199cbbda74b3(cx, fp.wrapping_add(25088), v282, v199, v346, v360.wrapping_sub(v349));
									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(24064), &v282, 16);
									v365 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(0u64)) as *const u8, iota(0), 16);
									v367 = ld_u64(((fp as u64).wrapping_add(24064).wrapping_add(8u64)) as *const u8, iota(0), 16);
									v368 = bsl_w(v282, v365, v220);
									v369 = bsl_w(v282, v367, v221);
									v370 = bsl_r(v282, splat(if true { u32::MAX } else { 0 }), v215);
									v371 = bic_r(v282, v45);
									v372 = any(&v371);
									if v372 {
										v374 = add_r(v211, splat(1u32 as u32));
										(v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221) = (v371, v374, v322, v327, v332, v370, v341, v340, v357, v358, v368, v369);
										continue 'l26;
									} else {
										(v224, v225, v226, v227, v228, v229, v230, v231) = (v327, v332, v357, v358, v368, v369, v340, v322);
										break 'b31;
									}
								} else {
									(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
									break 'b31;
								}
							} else {
								(v224, v225, v226, v227, v228, v229, v230, v231) = (v213, v214, v218, v219, v220, v221, v217, v212);
								break 'b31;
							}
						}
						'b37: {
							v232 = bic_r(v176, v45);
							v233 = fla((fp as u64).wrapping_add(25088), 104);
							cpy(at((fp as u64).wrapping_add(25088), iota(0), 104), l64(v39), &v232, 104);
							v235 = fla((fp as u64).wrapping_add(25124), 104);
							v236 = ld_u32(((fp as u64).wrapping_add(25124)) as *const u8, iota(0), 104);
							v237 = fla((fp as u64).wrapping_add(25176), 104);
							v238 = ld_u32(((fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
							v244 = add_r(v236, mul_r(add_r(mul_r(add_r(mul_r(v36, v238), v38), splat(6u32 as u32)), splat(v164 as u32)), splat(64u32 as u32)));
							v245 = lda_u64(v39, v232);
							sta_u64(add64(v245, cat_w(v244, R([vdupq_n_u32(0); 2]))), v232, v224);
							v249 = lda_u64(v39, v232);
							sta_u64(add64(v249, cat_w(add_r(v244, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v225);
							v254 = lda_u64(v39, v232);
							sta_u64(add64(v254, cat_w(add_r(v244, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v226);
							v259 = lda_u64(v39, v232);
							sta_u64(add64(v259, cat_w(add_r(v244, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v227);
							v264 = lda_u64(v39, v232);
							sta_u64(add64(v264, cat_w(add_r(v244, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v228);
							v269 = lda_u64(v39, v232);
							sta_u64(add64(v269, cat_w(add_r(v244, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v232, v229);
							v274 = lda_u64(v39, v232);
							v277 = add64(v274, cat_w(add_r(v244, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
							v278 = (v164 == 0u32);
							if v278 {
								v377 = bsl_r(v232, v231, splat(if v278 { u32::MAX } else { 0 }));
								v380 = v377;
								break 'b37;
							} else {
								v380 = splat(if v278 { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v381 = v380;
						v382 = bic_r(v232, v381);
						sta_u32(v277, v232, orr_r(v230, bsl_r(v382, splat(0u32 as u32), splat(65536u32 as u32))));
						v386 = any(&v232);
						if v386 {
							v388 = v164.wrapping_add(1u32);
							(v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v232, v388, v197, v198, v226, v227, v228, v229, v231);
							continue 'l21;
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

/// `wv_counts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifd419491ac0cfe69(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	'b5: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = i6d02f77bfac2b953(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
				v36 = add64(a2, splat64(324u64 as u64));
				v37 = lda_u32(v36, v1);
				v44 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v37, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v45 = ia3072332fb79b6bf(cx, fp.wrapping_add(2560), v1, a0, v44, splat(a4 as u32));
				v46 = ceq_r(v35, splat(4294967295u32 as u32));
				v47 = v46;
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v58 = lda_u32_o(add64(a0, cat_w(add_r(v45, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
					v62 = bsl_r(v48, ceq_r(cne_r(and_r(v58, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v46);
					v65 = v62;
					break 'b6;
				} else {
					v65 = v46;
					break 'b6;
				}
			}
			'b9: {
				v66 = v65;
				v67 = bic_r(v1, v66);
				v68 = any(&v67);
				if v68 {
					v70 = i75361b1309177e88(cx, fp.wrapping_add(2560), v67, a0, v45);
					v71 = bsl_r(v67, v70, v65);
					v74 = v71;
					break 'b9;
				} else {
					v74 = v65;
					break 'b9;
				}
			}
			'b12: {
				v75 = v74;
				v76 = bic_r(v1, v75);
				v77 = any(&v76);
				if v77 {
					v79 = lda_u32(v36, v76);
					v86 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v79, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v76);
					v87 = i8aebd8cb7b6b32e1(cx, fp.wrapping_add(4096), v76, a0, v86);
					v88 = ceq_r(v87, splat(0u32 as u32));
					v90 = orr_r(v88, ceq_r(v87, splat(5u32 as u32)));
					v92 = orr_r(v90, ceq_r(v87, splat(6u32 as u32)));
					v94 = orr_r(v92, ceq_r(v87, splat(10u32 as u32)));
					v97 = bsl_r(v76, orr_r(v94, ceq_r(v87, splat(11u32 as u32))), v74);
					v100 = v97;
					break 'b12;
				} else {
					v100 = v74;
					break 'b12;
				}
			}
			v101 = v100;
			v102 = and_r(v1, v101);
			v103 = bic_r(v1, v102);
			v104 = any(&v103);
			if v104 {
				v112 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v103);
				v113 = bsl_r(v103, v112, splat(4294967295u32 as u32));
				v53 = v113;
				break 'b5;
			} else {
				v53 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v51 = ia4d7349e7f4a70c3(cx, fp.wrapping_add(0), v1, v19, v23, v28, a3, a4);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifdac04f5a529df61(cx: Cx) {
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
	ie05ddf1ca6365452(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_srow`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife0433ac2193ff41(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v22: i64;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v28: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: i64;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v96: R<4>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v22 = 0i64;
		v24 = and_r(a5, splat(255u32 as u32));
		v26 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v27 = a3.wrapping_add(324u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a4), splat(0u32 as u32))));
		v35 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v3, v32), 1);
		v36 = i24ae4739b9d50461(cx, fp.wrapping_add(8704), v3, a1, v35, v24);
		v37 = add_r(v36, splat(4u32 as u32));
		v40 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v37), 1);
		v41 = i99181a855574700e(cx, fp.wrapping_add(8704), v3, a2, v40);
		v42 = add_r(splat(4u32 as u32), v24);
		v43 = (((v27 as u64)) as *const u32).read_unaligned();
		v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v43 as u32), a4), v42)));
		v50 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v3, v47), 1);
		v51 = add_r(v36, splat(12u32 as u32));
		v54 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v51), 1);
		v56 = cne_r(and_r(v54, splat(536870912u32 as u32)), splat(0u32 as u32));
		v60 = and_r(v56, cne_r(and_r(v50, splat(1073741824u32 as u32)), splat(0u32 as u32)));
		v61 = and_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = add_r(v36, splat(8u32 as u32));
			v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v64), 1);
			v69 = ceq_r(v26, sub_r(v67, splat(1u32 as u32)));
			v72 = orr_r(v69, ceq_r(v50, splat(2147483647u32 as u32)));
			v73 = and_r(v61, v72);
			v74 = bic_r(v61, v73);
			v76 = bsl_r(v74, and_r(v50, splat(1073741823u32 as u32)), v50);
			(v79, v80, v81) = (v73, v76, (0i64 as i64));
			break 'b3;
		} else {
			(v79, v80, v81) = (v13, v50, v22);
			break 'b3;
		}
	}
	'b6: {
		v82 = bic_r(v3, v79);
		v83 = any(&v82);
		if v83 {
			v88 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(3u32 as u32))));
			v91 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v82, v88), 1);
			v92 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(8704), v82, a0, a2, v41, v91, v80, v26);
			v93 = bsl_w(v82, v92, splat64(v81 as u64));
			v96 = v93;
			break 'b6;
		} else {
			v96 = splat64(v81 as u64);
			break 'b6;
		}
	}
	return v96;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife7cbc0e779cd77a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((v8 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `cache_is_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife86d45e0a0732ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife8f5f03e3c2f661(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: u32;
	'b4: {
		v1 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v22 = (l64(a0)[first(&v1) & 7] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = (l64(a1)[first(&v1) & 7] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v1) & 7] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v1, v33);
		v35 = orr_r(v30, v34);
		v36 = (l64(a3)[first(&v1) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a4)[first(&v1) & 7] as u64);
		v43 = eq64(a4, splat64(v41 as u64));
		v44 = bic_r(v1, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v1) & 7] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = orr_r(v45, v49);
		v51 = (l64(a6)[first(&v1) & 7] as u64);
		v53 = eq64(a6, splat64(v51 as u64));
		v54 = bic_r(v1, v53);
		v55 = orr_r(v50, v54);
		v56 = (l64(a7)[first(&v1) & 7] as u64);
		v58 = eq64(a7, splat64(v56 as u64));
		v59 = bic_r(v1, v58);
		v60 = orr_r(v55, v59);
		v61 = any(&v60);
		if v61 {
			v64 = lda_u32_o(add64(a7, splat64(320u64 as u64)), v1);
			v65 = sub_r(v64, splat(1u32 as u32));
			v66 = i31f47dc85768ba41(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
			v67 = and_r(v66, v65);
			(v73, v74, v75, v76, v77) = (v1, 0u32, v67, splat(v21 as u32), v15);
			'l3: loop {
				'b9: {
					v78 = any(&v73);
					if v78 {
						v86 = cle_r(splat(v74 as u32), v65);
						v87 = and_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v97 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v75), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v87);
								v99 = ceq_r(v97, splat(0u32 as u32));
								v100 = and_r(v87, v99);
								v101 = bsl_r(v100, splat(4294967295u32 as u32), v76);
								v102 = orr_r(v77, v100);
								v103 = bic_r(v87, v102);
								v104 = any(&v103);
								if v104 {
									v108 = i3c3c075cd8dcae37(cx, fp.wrapping_add(11776), v103, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v97, splat(1u32 as u32)), a11, a12);
									v109 = v108;
									v110 = and_r(v103, v109);
									v111 = bsl_r(v110, v75, v101);
									v112 = orr_r(v102, v110);
									v113 = bic_r(v103, v112);
									v116 = bsl_r(v113, and_r(add_r(v75, splat(1u32 as u32)), v65), v75);
									(v119, v120, v121) = (v112, v116, v111);
									break 'b12;
								} else {
									(v119, v120, v121) = (v102, v75, v101);
									break 'b12;
								}
							}
							v122 = bic_r(v87, v119);
							v123 = any(&v122);
							if v123 {
								v125 = v74.wrapping_add(1u32);
								(v73, v74, v75, v76, v77) = (v122, v125, v120, v121, v119);
								continue 'l3;
							} else {
								(v80, v81) = (v119, v121);
								break 'b9;
							}
						} else {
							(v80, v81) = (v77, v76);
							break 'b9;
						}
					} else {
						(v80, v81) = (v77, v76);
						break 'b9;
					}
				}
				v82 = bic_r(v1, v80);
				v83 = bsl_r(v82, splat(4294967295u32 as u32), v81);
				v71 = v83;
				break 'b4;
			}
		} else {
			v69 = i519b942efdafa7d0(cx, fp.wrapping_add(0), v1, v22, v26, v31, v36, v41, v46, v51, v56, a8, a9, a10, a11, a12);
			v71 = v69;
			break 'b4;
		}
	}
	return v71;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifea023115d633e20(cx: Cx) {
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
	i6297ea3418b21450(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifec8c6da37fb03f3(cx: Cx) {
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
	i0b1967fb6db202df(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifee6ec13d6a63018(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifee890db530ee15d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u32;
	let mut v28: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	(v16, v17, v18, v19) = (v0, 0u32, splat(v10 as u32), v5);
	'l1: loop {
		'b4: {
			v21 = 1232u32.wrapping_add(16u32.wrapping_mul(v17));
			v25 = (((base_on(&v16, (a0.wrapping_add(((v21.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
			v26 = (v25 != 0u32);
			if v26 {
				v33 = bsl_r(v16, eq64(splat64(((v25 as i64)) as u64), a1), splat(if v26 { u32::MAX } else { 0 }));
				v36 = v33;
				break 'b4;
			} else {
				v36 = splat(if v26 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b7: {
			v37 = v36;
			v38 = and_r(v16, v37);
			v39 = any(&v38);
			if v39 {
				v44 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v48 = bsl_r(v38, ceq_r(splat(((v44.wrapping_shr(8u32 as u32) & 255u32)) as u32), a2), v36);
				v51 = v48;
				break 'b7;
			} else {
				v51 = v36;
				break 'b7;
			}
		}
		'b12: {
			v52 = v51;
			v53 = and_r(v16, v52);
			v54 = bsl_r(v53, splat(v17 as u32), v18);
			v55 = orr_r(v19, v53);
			v56 = bic_r(v16, v55);
			v57 = any(&v56);
			if v57 {
				v59 = v17.wrapping_add(1u32);
				if v57 {
					if ((v59 < 83u32)) {
						(v16, v17, v18, v19) = (v56, v59, v54, v55);
						continue 'l1;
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
		v28 = bic_r(v0, v55);
		return bsl_r(v28, splat(4294967295u32 as u32), v54);
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifef7daa187286819(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: i64;
	let mut v42: i32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v84: R<2>;
	let mut v85: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v96: bool;
	let mut v99: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(((v22.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((v20.wrapping_add(((v22.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = v26.wrapping_add(v30);
		v35 = (((v20.wrapping_add(((v22.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = v22.wrapping_add(80u32);
		v39 = (((v36 & ((!7u32)))) as i64);
		v42 = (((v20.wrapping_add(((v36 as u64))) as u64)) as *const i32).read_unaligned();
		v46 = (v39.wrapping_add((((v42 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = (a2.wrapping_shr(32u64 as u32) as u32);
		v49 = (v35 as u64);
		v50 = v49.wrapping_add(1u64);
		v53 = (((((a2 as u32)) & v35)) as u64);
		if ((0u64 < v50)) {
			(v56, v57, v58, v59) = (v53, v8, 0u64, v19);
			'l3: loop {
				'b7: {
					v62 = v46.wrapping_add(8u32.wrapping_mul(((v56 as u32))));
					v65 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 == 0u32)) {
						v75 = orr_r(v57, v3);
						(v84, v85) = (v75, 4294967295u32);
						break 'b7;
					} else {
						v77 = v65.wrapping_sub(1u32);
						v81 = (((v20.wrapping_add(((v62.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v81 == v48)) {
							if ((v77 >= v26)) {
								if ((v77 < v31)) {
									v96 = if1d7dffa67181692(cx, fp.wrapping_add(4608), v3, a0, v77.wrapping_sub(v26), a1);
									if v96 {
										v99 = orr_r(v57, v3);
										(v84, v85) = (v99, v77);
										break 'b7;
									} else {
										(v84, v85) = (v57, v59);
										break 'b7;
									}
								} else {
									(v84, v85) = (v57, v59);
									break 'b7;
								}
							} else {
								(v84, v85) = (v57, v59);
								break 'b7;
							}
						} else {
							(v84, v85) = (v57, v59);
							break 'b7;
						}
					}
				}
				v86 = bic_r(v3, v84);
				v87 = any(&v86);
				if v87 {
					v102 = v58.wrapping_add(1u64);
					v104 = (v56.wrapping_add(1u64) & v49);
					if v87 {
						if ((v102 < v50)) {
							(v56, v57, v58, v59) = (v104, v84, v102, v85);
							continue 'l3;
						} else {
							(v68, v69) = (v84, v85);
							break 'b4;
						}
					} else {
						(v68, v69) = (v84, v85);
						break 'b4;
					}
				} else {
					(v68, v69) = (v84, v85);
					break 'b4;
				}
			}
		} else {
			(v68, v69) = (v8, v19);
			break 'b4;
		}
	}
	v70 = bic_r(v3, v68);
	return (if any(&v70) { 4294967295u32 } else { v69 });
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff3a4c898b021fcb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = if4d177b29973b08b(cx, fp.wrapping_add(9728), v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = if4d177b29973b08b(cx, fp.wrapping_add(16384), v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(9728), v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `desc_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff3a5bcec85d4d92(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i6a721c778bb11187(cx, fp.wrapping_add(0), v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

