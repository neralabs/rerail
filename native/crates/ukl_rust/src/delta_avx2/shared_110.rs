//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd47d41151130bbb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v130: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v132: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v133: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v431: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v399: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	'b4: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v19 = 0i64;
		v32 = false;
		v33 = 0u64;
		v34 = (l64(a0)[first(&v5)] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v5, v36);
		v38 = (l64(a1)[first(&v5)] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v5, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a2)[first(&v5)] as u64);
		v45 = eq64(a2, splat64(v43 as u64));
		v46 = bic_r(v5, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v5)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v5, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a4)[first(&v5)] as u64);
		v55 = eq64(a4, splat64(v53 as u64));
		v56 = bic_r(v5, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			v60 = add64(a4, splat64(324u64 as u64));
			v61 = lda_u32(v60, v5);
			v68 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
			v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
			v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v5);
			v79 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
			v80 = fla(cx.fp as u64 + 8704, 256);
			v81 = fla(cx.fp as u64 + 35840, 256);
			cpy(at((cx.fp as u64 + 35840), iota(0), 256), l64(a0), &v5, 176);
			v83 = fla(cx.fp as u64 + 36016, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v85 = fla(cx.fp as u64 + 36024, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 36032, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v89 = fla(cx.fp as u64 + 36040, 256);
			{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
			v93 = fla(cx.fp as u64 + 44032, 256);
			cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 35840), &v5, 256);
			v95 = fla(cx.fp as u64 + 16896, 256);
			cpyb((cx.fp as u64 + 16896), (cx.fp as u64 + 44032), &v5, 256);
			cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 16896), &v5, 256);
			(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v130 = any(&v103);
					if v130 {
						v136 = clt_r(v104, v79);
						v137 = and_r(v103, v136);
						v138 = any(&v137);
						if v138 {
							'b14: {
								v141 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v137, a1, v68, v104);
								v143 = add64(a1, cat_w(v141, R([vdupq_n_u32(0); 1])));
								v144 = lda_u32(v143, v137);
								v145 = bsl_r(v137, v144, v105);
								v146 = ceq_r(v145, splat(6u32 as u32));
								v149 = bsl_r(v137, orr_r(v146, ceq_r(v145, splat(8u32 as u32))), v106);
								v150 = v149;
								v151 = and_r(v137, v150);
								v152 = orr_r(v107, v151);
								v153 = bic_r(v137, v152);
								v154 = any(&v153);
								if v154 {
									'b15: {
										v159 = add64(a1, cat_w(add_r(v141, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v160 = lda_u32(v159, v153);
										v161 = bsl_r(v153, v160, v108);
										v162 = ceq_r(v161, splat(4294967295u32 as u32));
										v163 = v162;
										v164 = bic_r(v153, v163);
										v165 = any(&v164);
										if v165 {
											v194 = lda_u32(add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
											v196 = bsl_r(v164, and_r(v194, splat(255u32 as u32)), v109);
											v198 = bsl_r(v164, cne_r(v196, splat(255u32 as u32)), v162);
											(v201, v202) = (v198, v196);
											break 'b15;
										} else {
											(v201, v202) = (v162, v109);
											break 'b15;
										}
									}
									'b20: {
										v203 = v201;
										v204 = bic_r(v153, v203);
										v205 = any(&v204);
										if v205 {
											v207 = lda_u32(v143, v204);
											v208 = bsl_r(v204, v207, v110);
											v210 = bsl_r(v204, ceq_r(v208, splat(7u32 as u32)), v201);
											(v213, v214) = (v210, v208);
											break 'b20;
										} else {
											(v213, v214) = (v201, v110);
											break 'b20;
										}
									}
									v215 = v213;
									v216 = and_r(v153, v215);
									v217 = bic_r(v153, v216);
									v218 = any(&v217);
									if v218 {
										'b25: {
											v223 = lda_u32(add64(a1, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v217);
											v224 = bsl_r(v217, v223, v111);
											v225 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v217, a2, v224);
											v226 = ceq_r(v225, splat(4294967295u32 as u32));
											v227 = v226;
											v228 = bic_r(v217, v227);
											v229 = any(&v228);
											if v229 {
												v238 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v228);
												v239 = bsl_r(v228, v238, v112);
												v241 = bsl_r(v228, ceq_r(v239, splat(4294967295u32 as u32)), v226);
												(v244, v245) = (v241, v239);
												break 'b25;
											} else {
												(v244, v245) = (v226, v112);
												break 'b25;
											}
										}
										'b28: {
											v246 = v244;
											v247 = bic_r(v217, v246);
											v248 = any(&v247);
											if v248 {
												v256 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v247);
												v257 = bsl_r(v247, v256, v113);
												v259 = lda_u32(add64(a2, splat64(324u64 as u64)), v247);
												v265 = lda_u32(add64(a2, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v247);
												v267 = bsl_r(v247, cne_r(v265, splat(0u32 as u32)), v114);
												v269 = bsl_r(v247, ceq_r(v267, R([vdupq_n_u32(0); 1])), v244);
												(v272, v273, v274) = (v269, v257, v267);
												break 'b28;
											} else {
												(v272, v273, v274) = (v244, v113, v114);
												break 'b28;
											}
										}
										v275 = v272;
										v276 = and_r(v217, v275);
										v277 = orr_r(v216, v276);
										v278 = bic_r(v217, v152);
										v279 = bic_r(v278, v277);
										v280 = any(&v279);
										if v280 {
											'b33: {
												v282 = lda_u32(v159, v279);
												v283 = bsl_r(v279, v282, v115);
												v284 = add_r(splat(4u32 as u32), v283);
												v285 = lda_u32(v60, v279);
												v286 = bsl_r(v279, v285, v116);
												v291 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, a5), v284))), v117);
												v294 = lda_u32(add64(a4, cat_w(v291, R([vdupq_n_u32(0); 1]))), v279);
												v297 = add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v298 = lda_u32(v297, v279);
												v301 = bsl_r(v279, and_r(R(core::array::from_fn(|r| vshlq_u32(v298.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v118);
												v303 = ceq_r(v301, splat(2u32 as u32));
												v304 = and_r(v279, v303);
												v305 = bic_r(v279, v303);
												v306 = any(&v304);
												if v306 {
													v309 = id453c3419d3622a6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v304, a2, a3, v225);
													v310 = bsl_r(v304, v309, v119);
													v313 = v310;
													break 'b33;
												} else {
													v313 = v119;
													break 'b33;
												}
											}
											'b36: {
												v314 = bsl_r(v305, splat(4294967295u32 as u32), v313);
												v315 = ceq_r(v314, splat(4294967295u32 as u32));
												v318 = and_r(v315, cne_r(and_r(v294, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v319 = v318;
												v320 = and_r(v279, v319);
												v321 = any(&v320);
												if v321 {
													v323 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v320, a2, a3, v225);
													v325 = bsl_r(v320, cne_r(v323, splat(4294967295u32 as u32)), v318);
													v328 = v325;
													break 'b36;
												} else {
													v328 = v318;
													break 'b36;
												}
											}
											'b39: {
												v329 = v328;
												v330 = and_r(v279, v329);
												v331 = bic_r(v279, v329);
												v332 = any(&v330);
												if v332 {
													v334 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v335 = i1ea4e3ea60d4215c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v336 = lda_u64(a3, v330);
													v338 = lda_u32(add64(a3, splat64(24u64 as u64)), v330);
													v343 = lda_u32(add64(v336, mul64(cat_w(add_r(v338, v335), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v330);
													v344 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v330, a0, v343);
													v345 = bsl_w(v330, v344, v120);
													v347 = lda_u32(add64(v345, splat64(344u64 as u64)), v330);
													v348 = bsl_r(v330, v347, v121);
													v350 = i565054571764f59c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a0, a3, v334, v294, sub_r(v348, splat(1u32 as u32)));
													v351 = bsl_w(v330, v350, v122);
													(v354, v355, v356) = (v351, v345, v348);
													break 'b39;
												} else {
													(v354, v355, v356) = (v122, v120, v121);
													break 'b39;
												}
											}
											'b44: {
												v357 = any(&v331);
												if v357 {
													'b45: {
														v360 = cne_r(v314, splat(4294967295u32 as u32));
														v361 = and_r(v331, v360);
														v362 = bic_r(v331, v360);
														v363 = any(&v361);
														if v363 {
															v378 = lda_u64(a3, v361);
															v380 = lda_u32(add64(a3, splat64(24u64 as u64)), v361);
															v385 = lda_u32(add64(v378, mul64(cat_w(add_r(v380, v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v361);
															v386 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v361, a0, v385);
															v387 = bsl_w(v361, v386, v123);
															v389 = lda_u32(add64(v387, splat64(344u64 as u64)), v361);
															v390 = bsl_r(v361, v389, v124);
															v392 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v361, v387, v294, sub_r(v390, splat(1u32 as u32)));
															v393 = bsl_w(v361, v392, v354);
															(v396, v397, v398) = (v393, v387, v390);
															break 'b45;
														} else {
															(v396, v397, v398) = (v354, v123, v124);
															break 'b45;
														}
													}
													v399 = any(&v362);
													if v399 {
														v401 = lda_u32(v297, v362);
														v404 = bsl_r(v362, and_r(R(core::array::from_fn(|r| vshlq_u32(v401.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v125);
														v405 = lda_u32(v60, v362);
														v406 = bsl_r(v362, v405, v126);
														v411 = bsl_r(v362, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v406, a5), splat(2u32 as u32)))), v127);
														v414 = lda_u32(add64(a4, cat_w(v411, R([vdupq_n_u32(0); 1]))), v362);
														v416 = idf895e984c1884a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, v80, v225, v404, v414);
														v423 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v362);
														v424 = bsl_r(v362, v423, v128);
														v426 = i64f9dcea3803512e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, a0, v416, v294, sub_r(v424, splat(1u32 as u32)));
														v427 = bsl_w(v362, v426, v396);
														(v366, v367, v368, v369, v370, v371, v372) = (v427, v397, v398, v404, v406, v411, v424);
														break 'b44;
													} else {
														(v366, v367, v368, v369, v370, v371, v372) = (v396, v397, v398, v125, v126, v127, v128);
														break 'b44;
													}
												} else {
													(v366, v367, v368, v369, v370, v371, v372) = (v354, v123, v124, v125, v126, v127, v128);
													break 'b44;
												}
											}
											v374 = lt64s(v129, v366);
											v375 = and_r(v279, v374);
											v376 = bsl_w(v375, v366, v129);
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v283, v286, v291, v301, v314, v355, v356, v366, v367, v368, v369, v370, v371, v372, v376);
											break 'b14;
										} else {
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
											break 'b14;
										}
									} else {
										(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
										break 'b14;
									}
								} else {
									(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
									break 'b14;
								}
							}
							if v154 {
								v431 = bsl_r(v153, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v153, v431, v145, v149, v152, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189);
								continue 'l3;
							} else {
								v132 = v189;
								break 'b9;
							}
						} else {
							v132 = v129;
							break 'b9;
						}
					} else {
						v132 = v129;
						break 'b9;
					}
				}
				v133 = add64(v132, splat64((1i64 as i64) as u64));
				v101 = v133;
				break 'b4;
			}
		} else {
			v99 = ic2870ebf066181ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v34, v38, v43, v48, v53, a5);
			v101 = v99;
			break 'b4;
		}
	}
	return v101;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd941a145decc713(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i5f4716e507afe359(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdbb8f942341c818(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: u64;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v136: u64;
	let mut v140: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: u64;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u64;
	let mut v172: u64;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: u64;
	let mut v198: u64;
	let mut v201: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				'b15: {
					v115 = fla(cx.fp as u64 + 19968, 208);
					v116 = fla(cx.fp as u64 + 26624, 208);
					id513a1e0655bb46b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v62, v65, false);
					v118 = (cx.fp as u64 + 75776);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v118 as u64); 8], &v111, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v111, 208);
					v121 = fla(cx.fp as u64 + 33280, 64);
					v122 = v62.wrapping_add(4u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v123);
					v125 = fla(cx.fp as u64 + 20172, 208);
					v126 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v127 = (((cx.fp as u64 + 20172).wrapping_add(first(&v111) as u64 * 208)) as *const u32).read_unaligned();
					v128 = fla(cx.fp as u64 + 35328, 64);
					v130 = splat(if ((v124 == v124)) { u32::MAX } else { 0 });
					v131 = bic_r(v111, v130);
					v132 = any(&v131);
					if v132 {
						if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v124, v127);
						v136 = (cx.fp as u64 + 59392);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), [(v136 as u64); 8], &v111, 64);
						break 'b15;
					} else {
						if0673af4fd783d13(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v124, v127);
						v140 = (cx.fp as u64 + 59392);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), [(v140 as u64); 8], &v111, 64);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v111, 64);
					v144 = (((v122 as u64)) as *const u32).read_unaligned();
					v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v144);
					v146 = fla(cx.fp as u64 + 37632, 104);
					v148 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v148);
					v150 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v111, 64);
					v152 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v153 = (((cx.fp as u64 + 56320).wrapping_add(first(&v111) as u64 * 64)) as *const u64).read_unaligned();
					v155 = (((v153.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v156 = fla(cx.fp as u64 + 40960, 104);
					v158 = splat(if ((v149 == v149)) { u32::MAX } else { 0 });
					v159 = bic_r(v111, v158);
					v160 = (l64(v115)[first(&v111)] as u64);
					v162 = eq64(v115, splat64(v160 as u64));
					v163 = bic_r(v111, v162);
					v164 = orr_r(v159, v163);
					v165 = any(&v164);
					if v165 {
						i8cd61860242afed6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v149, v160, v155);
						v168 = (cx.fp as u64 + 81920);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), [(v168 as u64); 8], &v111, 104);
						break 'b18;
					} else {
						i8cd61860242afed6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v149, v160, v155);
						v172 = (cx.fp as u64 + 81920);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), [(v172 as u64); 8], &v111, 104);
						break 'b18;
					}
				}
				'b21: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v111, 104);
					v176 = fla(cx.fp as u64 + 44288, 352);
					v177 = (l64(v121)[first(&v111)] as u64);
					v179 = eq64(v121, splat64(v177 as u64));
					v180 = bic_r(v111, v179);
					v181 = orr_r(v163, v180);
					v183 = splat(if ((v145 == v145)) { u32::MAX } else { 0 });
					v184 = bic_r(v111, v183);
					v185 = orr_r(v181, v184);
					v186 = (l64(v146)[first(&v111)] as u64);
					v188 = eq64(v146, splat64(v186 as u64));
					v189 = bic_r(v111, v188);
					v190 = orr_r(v185, v189);
					v191 = any(&v190);
					if v191 {
						i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v160, v177, v145, v186);
						v194 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v194 as u64); 8], &v111, 352);
						break 'b21;
					} else {
						i199bf6cc4f5f1dfc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v160, v177, v145, v186);
						v198 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v198 as u64); 8], &v111, 352);
						break 'b21;
					}
				}
				v201 = (l64(v176)[first(&v111)] as u64);
				ibd2738f3212cfed7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v201, v145, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_is_statement`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdbd17aef6d7329f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = cne_r(a1, splat(0u32 as u32));
				v13 = v12;
				v14 = and_r(v0, v13);
				v15 = any(&v14);
				if v15 {
					v21 = add64(a0, splat64(8u64 as u64));
					v22 = lda_u64(v21, v14);
					v23 = add64(a0, splat64(32u64 as u64));
					v24 = lda_u64(v21, v14);
					v25 = id6c49d9ece9749b6(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v14, v22, v23, v24, a1);
					v27 = bsl_r(v14, ceq_r(v25, splat(0u32 as u32)), v12);
					v30 = v27;
					break 'b6;
				} else {
					v30 = v12;
					break 'b6;
				}
			}
			v31 = v30;
			v32 = and_r(v0, v31);
			v33 = any(&v32);
			if v33 {
				v35 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v32, a0, a1);
				v36 = bsl_r(v32, v35, v30);
				v19 = v36;
				break 'b5;
			} else {
				v19 = v30;
				break 'b5;
			}
		} else {
			v17 = ic4941bdd85ee82a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdbf55024b1129e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ied165d619c70be1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ica3338491711d6c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdcd0df7222b09bb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i5f4716e507afe359(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, splat(a3 as u32));
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifde8ae5dc11fdebe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v4, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v4, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v4, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v38);
		v40 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
		v41 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v42 = add64(v40, splat64(12u64 as u64));
		v43 = lda_u32(v42, v4);
		v45 = cge_r(v43, v41);
		v46 = and_r(v4, v45);
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			v50 = mul_r(splat(16u32 as u32), v43);
			sta_u32(v42, v47, v50);
			v52 = add64(v40, splat64(16u64 as u64));
			v53 = lda_u32(v52, v47);
			sta_u32(v52, v47, eor_r(v53, splat(1u32 as u32)));
			v57 = bsl_r(v47, clt_r(v50, v41), splat(if false { u32::MAX } else { 0 }));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v60;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f43cf1784de7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife65c97724990058(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla(cx.fp as u64 + 512, 24);
	zrob((cx.fp as u64 + 512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 520, 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ifbd15a790e1f48ed(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 524, 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = ib0a2f7288b67bcf2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 528, 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1536, 24);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 512), &v1, 24);
	return ;
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6ac61744a9c5a2(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ia867c0a3bcca229a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = if48e2bf030296a06(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `sk_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6c623e706fd671(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	v4 = k;
	v14 = lo::<1, 2>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words1(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `k0_free_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifec69eacf7d8a035(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: bool;
	let mut v57: bool;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v10 = (v9 as u32);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (0u32 < a1);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b6: {
		if v23 {
			v28 = (((a0.wrapping_add(((v10.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 8u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v23;
			break 'b6;
		}
	}
	'b10: {
		if v32 {
			(v13, v14) = (0u32, v10);
			'l9: loop {
				v15 = v13.wrapping_add(1u32);
				v16 = any(&v1);
				if v16 {
					v39 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v16 {
						'b17: {
							v42 = (v39 != 0u32);
							if v42 {
								v45 = (v15 < a1);
								v48 = v45;
								break 'b17;
							} else {
								v48 = v42;
								break 'b17;
							}
						}
						'b20: {
							if v48 {
								v53 = (((a0.wrapping_add(((v39.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v54 = (v53 == 8u32);
								v57 = v54;
								break 'b20;
							} else {
								v57 = v48;
								break 'b20;
							}
						}
						if v57 {
							(v13, v14) = (v15, v39);
							continue 'l9;
						} else {
							v18 = v15;
							break 'b10;
						}
					} else {
						v18 = v15;
						break 'b10;
					}
				} else {
					v18 = v15;
					break 'b10;
				}
			}
		} else {
			v18 = 0u32;
			break 'b10;
		}
	}
	return v18;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifed91fbc18de4168(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v67: u32;
	let mut v69: bool;
	let mut v132: u32;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	'b3: {
		v2 = k;
		v8 = 0u32;
		v20 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
		v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v23 as u32));
		v25 = fla(cx.fp as u64 + 6912, 144);
		v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v28 = fla(cx.fp as u64 + 11520, 80);
		v29 = (l64(a0)[first(&v2)] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v27 as u32));
			v36 = fla(cx.fp as u64 + 27648, 80);
			cpyb((cx.fp as u64 + 11520), (cx.fp as u64 + 27648), &v2, 80);
			break 'b3;
		} else {
			if745e570d8861c89(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v29, v27);
			v40 = fla(cx.fp as u64 + 27648, 80);
			cpyb((cx.fp as u64 + 11520), (cx.fp as u64 + 27648), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v44 = fla(cx.fp as u64 + 7008, 144);
	v45 = (cx.fp as u64 + 6152);
	v46 = (((v45 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v46 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v49, v50) = (0u32, v8);
	'l4: loop {
		'b9: {
			v51 = add64(v25, splat64(80u64 as u64));
			v53 = ((v49 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			v55 = (((v45 as u64)) as *const u32).read_unaligned();
			v57 = splat(if ((v49 < v55)) { u32::MAX } else { 0 });
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v57);
			v60 = (((base_on(&v58, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v67 = if any(&v59) { 0u32 } else { (if any(&v58) { ((((v60.wrapping_shr(((16u32.wrapping_mul(v49) as u64)) as u32) as u32)) & 65535u32)) } else { v50 }) };
			{ let i = words1(iota(0)); stj_u32(v2, splat(v67 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v69 = any(&v2);
			if v69 {
				v132 = v49.wrapping_add(1u32);
				if v69 {
					if ((v132 < 4u32)) {
						(v49, v50) = (v132, v67);
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v71 = fla(cx.fp as u64 + 7016, 144);
		v72 = (cx.fp as u64 + 6156);
		v73 = (((v72 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v73 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 7048, 144);
		v76 = (((v72 as u64)) as *const u32).read_unaligned();
		v77 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v79 = fla(cx.fp as u64 + 19552, 104);
		v80 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v81 = add64(v77, splat64(80u64 as u64));
		v82 = (l64(v24)[first(&v2)] as u64);
		v83 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v84 = i8909b5d76a2025e5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v82, splat(v76 as u32), v83, v81);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v84, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v87 = fla(cx.fp as u64 + 7020, 144);
		v88 = fla(cx.fp as u64 + 6960, 144);
		v89 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v90 = fla(cx.fp as u64 + 6956, 144);
		v91 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v89, v91), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v94 = fla(cx.fp as u64 + 7024, 144);
		v95 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v95, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v100 = fla(cx.fp as u64 + 7028, 144);
		v102 = lda_u64(add64(v24, splat64(352u64 as u64)), v2);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<1, 2>(v102))), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v106 = fla(cx.fp as u64 + 7032, 144);
		v107 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v107, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v110 = fla(cx.fp as u64 + 7036, 144);
		v111 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v112 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v114 = add_r(mul_r(splat(4u32 as u32), v112), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v111, and_r(v114, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v119 = fla(cx.fp as u64 + 7040, 144);
		v120 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v121 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v120, mul_r(splat(8u32 as u32), v121)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v125 = fla(cx.fp as u64 + 7044, 144);
		v126 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v126, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v129 = fla(cx.fp as u64 + 14336, 144);
		cpyb((cx.fp as u64 + 14336), (cx.fp as u64 + 6912), &v2, 144);
		return ;
	}
}

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifefab9fbf589861b(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20, v21) = (v0, splat(a1 as u32), splat(v5 as u32), v4);
			'l3: loop {
				'b9: {
					v22 = any(&v18);
					if v22 {
						v28 = cne_r(v19, splat(4294967295u32 as u32));
						v29 = and_r(v18, v28);
						v30 = any(&v29);
						if v30 {
							'b12: {
								v33 = fla(cx.fp as u64 + 7424, 80);
								v34 = fla(cx.fp as u64 + 9984, 80);
								v35 = (l64(a0)[first(&v29)] as u64);
								v37 = eq64(a0, splat64(v35 as u64));
								v38 = bic_r(v29, v37);
								v39 = any(&v38);
								if v39 {
									ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v19);
									v43 = fla(cx.fp as u64 + 22016, 80);
									cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 22016), &v29, 80);
									break 'b12;
								} else {
									ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, v35, v19);
									v47 = fla(cx.fp as u64 + 22016, 80);
									cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 22016), &v29, 80);
									break 'b12;
								}
							}
							'b15: {
								cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 9984), &v29, 80);
								v51 = ic6bb34e95126f3d1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v29, a0, v33, a2);
								v52 = cne_r(v51, splat(4294967295u32 as u32));
								v53 = v52;
								v54 = and_r(v29, v53);
								v55 = any(&v54);
								if v55 {
									v57 = idc8379d0c001cb8b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v54, a0, splat(a1 as u32), v51);
									v58 = bsl_r(v54, v57, v52);
									v61 = v58;
									break 'b15;
								} else {
									v61 = v52;
									break 'b15;
								}
							}
							v62 = v61;
							v63 = and_r(v29, v62);
							v64 = bsl_r(v63, v51, v20);
							v65 = orr_r(v21, v63);
							v66 = bic_r(v29, v65);
							v67 = fla(cx.fp as u64 + 7476, 80);
							v68 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
							v69 = bsl_r(v66, v68, v19);
							(v18, v19, v20, v21) = (v66, v69, v64, v65);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v24 = bic_r(v0, v21);
				v25 = bsl_r(v24, splat(4294967295u32 as u32), v20);
				v16 = v25;
				break 'b4;
			}
		} else {
			v14 = ia7396d2d964e181b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v16 = v14;
			break 'b4;
		}
	}
	return v16;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff045e865c06f23c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4680d46b422e8f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		} else {
			i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35328, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25088, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32256, 64);
		cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28416, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		} else {
			ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 57856, 104);
			cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
			break 'b6;
		}
	}
	cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
	cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25188, 104);
	v75 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v77 = cne_r(v75, splat(0u32 as u32));
	v78 = bic_r(v73, v77);
	return bsl_r(v73, bsl_r(v78, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4949d74d81c376(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v42: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v43: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	'b5: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v21 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v4), R([vdupq_n_u32(0); 1]));
			v22 = v21;
			v23 = and_r(v4, v22);
			v24 = bic_r(v4, v23);
			v25 = any(&v24);
			if v25 {
				(v33, v34, v35, v36, v37, v38, v39) = (v24, splat(1u32 as u32), splat(v9 as u32), splat64(v7 as u64), splat64(v7 as u64), splat64(0u64 as u64), splat64(v7 as u64));
				'l6: loop {
					'b11: {
						v40 = any(&v33);
						if v40 {
							v45 = add64(a0, splat64(160u64 as u64));
							v46 = lda_u32(v45, v33);
							v48 = clt_r(v46, splat(32u32 as u32));
							v49 = and_r(v33, v48);
							v50 = bic_r(v33, v48);
							v51 = lda_u32(v45, v49);
							v53 = bsl_r(v50, splat(32u32 as u32), bsl_r(v49, v51, v35));
							v55 = clt_r(v34, v53);
							v56 = and_r(v33, v55);
							v57 = any(&v56);
							if v57 {
								'b14: {
									v61 = lda_u32(add64(a0, splat64(84u64 as u64)), v56);
									v62 = cat_w(v61, R([vdupq_n_u32(0); 1]));
									v63 = cat_w(v34, R([vdupq_n_u32(0); 1]));
									v68 = bsl_w(v56, add64(shr64(add64(mul64(v62, v63), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), v36);
									v69 = add64(a0, splat64(240u64 as u64));
									v70 = lda_u64(v69, v56);
									v72 = ge64(v68, v70);
									v73 = and_r(v56, v72);
									v74 = bic_r(v56, v73);
									v75 = bic_r(v74, v23);
									v76 = any(&v75);
									if v76 {
										v79 = lda_u64(v69, v75);
										v82 = mul64(sub64(sub64(v79, v68), splat64(1u64 as u64)), splat64(64u64 as u64));
										v83 = lda_u32(v45, v75);
										v84 = cat_w(v83, R([vdupq_n_u32(0); 1]));
										v85 = bsl_w(v75, { let w0 = l64(v82); let w1 = l64(v84); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
										v86 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v63), splat(63)));
										v88 = lt64(v86, v85);
										v89 = and_r(v75, v88);
										v90 = bic_r(v75, v88);
										v92 = bsl_w(v90, v85, bsl_w(v89, v86, v37));
										v94 = lt64(v38, v92);
										v95 = and_r(v75, v94);
										v96 = bic_r(v75, v94);
										v98 = bsl_w(v96, v38, bsl_w(v95, v92, v39));
										v99 = bsl_w(v75, v98, v38);
										(v102, v103, v104) = (v92, v99, v98);
										break 'b14;
									} else {
										(v102, v103, v104) = (v37, v38, v39);
										break 'b14;
									}
								}
								v105 = bic_r(v56, v23);
								v106 = any(&v105);
								if v106 {
									v109 = bsl_r(v105, add_r(v34, splat(1u32 as u32)), v34);
									(v33, v34, v35, v36, v37, v38, v39) = (v105, v109, v53, v68, v102, v103, v104);
									continue 'l6;
								} else {
									v42 = v103;
									break 'b11;
								}
							} else {
								v42 = v38;
								break 'b11;
							}
						} else {
							v42 = v38;
							break 'b11;
						}
					}
					v43 = bsl_w(v24, v42, splat64(0u64 as u64));
					v29 = v43;
					break 'b5;
				}
			} else {
				v29 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v27 = i93a5858f25351d99(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14);
			v29 = splat64(v27 as u64);
			break 'b5;
		}
	}
	return v29;
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff679e1f709ab253(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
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
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v69: R<1>;
	'b5: {
		v1 = k;
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(0u32 as u32));
			v19 = and_r(v1, v18);
			v20 = bic_r(v1, v19);
			v21 = any(&v20);
			if v21 {
				(v29, v30, v31, v32, v33, v34) = (v20, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v19);
				'l6: loop {
					'b11: {
						v35 = any(&v29);
						if v35 {
							v43 = lda_u32(add64(a0, splat64(320u64 as u64)), v29);
							v44 = bsl_r(v29, v43, v31);
							v46 = clt_r(v30, v44);
							v47 = and_r(v29, v46);
							v48 = any(&v47);
							if v48 {
								v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v30), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
								v58 = bsl_r(v47, v57, v32);
								v60 = ceq_r(v58, a1);
								v61 = and_r(v47, v60);
								v62 = bsl_r(v61, v30, v33);
								v63 = orr_r(v34, v61);
								v64 = bic_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v69 = bsl_r(v64, add_r(v30, splat(1u32 as u32)), v30);
									(v29, v30, v31, v32, v33, v34) = (v64, v69, v44, v58, v62, v63);
									continue 'l6;
								} else {
									(v37, v38) = (v63, v62);
									break 'b11;
								}
							} else {
								(v37, v38) = (v34, v33);
								break 'b11;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b11;
						}
					}
					v39 = bic_r(v20, v37);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v38);
					v25 = v40;
					break 'b5;
				}
			} else {
				v25 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v23 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd9a2aea71740d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = idfd29dff14379919(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words1(v172)[first(&v96)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i243b1db87c5b0813(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffcf0ab8e0fe64d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v20 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v1, v20), 1);
		v24 = i4c7999fe9b20ecd0(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add_r(a8, splat(8u32 as u32));
			v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v27, v30), 1);
			v34 = id1c0f2146ce7f6f3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v27, a0, v23, v24, v33);
			v35 = bsl_w(v27, v34, splat64((0i64 as i64) as u64));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v38;
}

