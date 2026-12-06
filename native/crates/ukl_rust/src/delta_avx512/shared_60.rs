//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_regex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idafbbad69cdb76a8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v74: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: i64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: u64;
	let mut v60: i64;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v137: i64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: i64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: i64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: i64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v203: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: u64;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: R<1>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v269: bool;
	let mut v339: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v271: R<1>;
	let mut v285: u64;
	let mut v286: u64;
	let mut v287: u64;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v329: i64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: i64;
	let mut v334: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v325: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v36 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v2, a0, a4, 30u32);
		v38 = cne_r(v36, splat(4294967295u32 as u32));
		v39 = and_r(v2, v38);
		v40 = any(&v39);
		if v40 {
			v42 = a0.wrapping_add(8u64);
			v43 = (((v42 as u64)) as *const u64).read_unaligned();
			v44 = a0.wrapping_add(40u64);
			v45 = (((v42 as u64)) as *const u64).read_unaligned();
			v46 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v39, v43, v44, v45, v36);
			(v70, v71, v72, v73) = (v39, v46, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v74 = any(&v70);
				if v74 {
					v77 = cne_r(v71, splat(4294967295u32 as u32));
					v78 = and_r(v70, v77);
					v79 = any(&v78);
					if v79 {
						v82 = i69873713621c946e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v78, a0, v71);
						v83 = v82;
						v84 = and_r(v78, v83);
						v86 = ceq_r(v72, splat(0u32 as u32));
						v87 = and_r(v84, v86);
						v88 = bsl_r(v87, v71, v73);
						v90 = bsl_r(v84, add_r(v72, splat(1u32 as u32)), v72);
						if v79 {
							v93 = (((v42 as u64)) as *const u64).read_unaligned();
							v94 = (((v42 as u64)) as *const u64).read_unaligned();
							v95 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v78, v93, v44, v94, v71);
							v96 = (((v42 as u64)) as *const u64).read_unaligned();
							v97 = (((v42 as u64)) as *const u64).read_unaligned();
							v98 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v78, v96, v44, v97, v36);
							v100 = clt_r(v95, v98);
							v101 = bic_r(v78, v100);
							v102 = bsl_r(v101, splat(4294967295u32 as u32), v95);
							(v70, v71, v72, v73) = (v78, v102, v90, v88);
							continue 'l3;
						} else {
							(v49, v50) = (v90, v88);
							break 'b4;
						}
					} else {
						(v49, v50) = (v72, v73);
						break 'b4;
					}
				} else {
					(v49, v50) = (v72, v73);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v51 = ne64(a5, splat64((0i64 as i64) as u64));
		v52 = v51;
		v53 = and_r(v2, v52);
		v55 = (((base_on(&v53, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v56 = eq64(a5, splat64(v55 as u64));
		v57 = v56;
		v58 = bic_r(v53, v57);
		v59 = a0.wrapping_add(256u64);
		v60 = (((base_on(&v58, (v59 as u64)) as u64)) as *const i64).read_unaligned();
		v61 = eq64(a5, splat64(v60 as u64));
		v66 = and_r(v51, orr_r(v56, and_r(v61, ceq_r(v49, splat(3u32 as u32)))));
		v67 = and_r(v2, v66);
		v68 = any(&v67);
		if v68 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v67)] as u32));
			(v108, v109) = (v67, 19u32);
			break 'b11;
		} else {
			(v108, v109) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v110 = bic_r(v2, v108);
		v111 = any(&v110);
		if v111 {
			'b19: {
				v113 = ceq_r(v50, splat(4294967295u32 as u32));
				v114 = v113;
				v115 = bic_r(v110, v114);
				v116 = any(&v115);
				if v116 {
					v121 = fla((cx.fp as u64).wrapping_add(3072), 24);
					v122 = i746e28f447c8695f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v115, splat64(a0 as u64), v50, v121);
					v124 = bsl_r(v115, ceq_r(v122, R([vdupq_n_u32(0); 1])), v113);
					v127 = v124;
					break 'b19;
				} else {
					v127 = v113;
					break 'b19;
				}
			}
			v128 = v127;
			v129 = and_r(v110, v128);
			v130 = bsl_r(v129, splat(4294967295u32 as u32), splat(v109 as u32));
			v131 = orr_r(v108, v129);
			v132 = bic_r(v110, v131);
			v133 = any(&v132);
			if v133 {
				'b24: {
					v135 = and_r(v132, v52);
					v136 = a0.wrapping_add(248u64);
					v137 = (((base_on(&v135, (v136 as u64)) as u64)) as *const i64).read_unaligned();
					v138 = eq64(a5, splat64(v137 as u64));
					v139 = v138;
					v140 = bic_r(v135, v139);
					v141 = (((base_on(&v140, (v59 as u64)) as u64)) as *const i64).read_unaligned();
					v144 = and_r(v51, orr_r(v138, eq64(a5, splat64(v141 as u64))));
					v145 = v144;
					v146 = and_r(v132, v145);
					v147 = any(&v146);
					if v147 {
						v150 = fla((cx.fp as u64).wrapping_add(3072), 24);
						v151 = ia092dc863be62950(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v146, v150);
						v152 = bsl_r(v146, v151, v144);
						v155 = v152;
						break 'b24;
					} else {
						v155 = v144;
						break 'b24;
					}
				}
				'b27: {
					v156 = v155;
					v157 = and_r(v132, v156);
					v158 = any(&v157);
					if v158 {
						(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v157)] as u32));
						v161 = bsl_r(v157, splat(20u32 as u32), v130);
						v162 = orr_r(v131, v157);
						(v165, v166) = (v162, v161);
						break 'b27;
					} else {
						(v165, v166) = (v131, v130);
						break 'b27;
					}
				}
				v167 = bic_r(v132, v165);
				v168 = any(&v167);
				if v168 {
					v170 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
					v172 = orr_r(v170, eq64(a5, splat64((0i64 as i64) as u64)));
					v173 = v172;
					v174 = bic_r(v167, v173);
					v175 = (((base_on(&v174, (v136 as u64)) as u64)) as *const i64).read_unaligned();
					v176 = ne64(a5, splat64(v175 as u64));
					v177 = v176;
					v178 = and_r(v174, v177);
					v179 = (((base_on(&v178, (v59 as u64)) as u64)) as *const i64).read_unaligned();
					v183 = orr_r(v172, and_r(v176, ne64(a5, splat64(v179 as u64))));
					v184 = and_r(v167, v183);
					v185 = bsl_r(v184, splat(4294967295u32 as u32), v166);
					v186 = orr_r(v165, v184);
					v187 = bic_r(v167, v186);
					v188 = any(&v187);
					if v188 {
						v191 = a0.wrapping_add(8u64);
						v192 = (((v191 as u64)) as *const u64).read_unaligned();
						v193 = a0.wrapping_add(40u64);
						v194 = (((v191 as u64)) as *const u64).read_unaligned();
						v195 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v187, v192, v193, v194, a2);
						v196 = add_r(a2, splat(1u32 as u32));
						(v199, v200) = (v187, v196);
						'l32: loop {
							'b37: {
								v201 = any(&v199);
								if v201 {
									v206 = clt_r(v200, v195);
									v207 = and_r(v199, v206);
									v208 = any(&v207);
									if v208 {
										'b42: {
											v211 = a0.wrapping_add(24u64);
											v212 = (((v211 as u64)) as *const u64).read_unaligned();
											v213 = (((v191 as u64)) as *const u64).read_unaligned();
											v214 = (((v191 as u64)) as *const u64).read_unaligned();
											v215 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v207, v213, v193, v214, v200);
											v217 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v215));
											v220 = ld_u32((0u64.wrapping_add((v212 as u64))) as *const u8, ix_on(v207, v217), 1);
											v223 = cne_r(and_r(v220, splat(65535u32 as u32)), splat(42u32 as u32));
											v224 = and_r(v207, v223);
											v225 = bic_r(v207, v224);
											v226 = bic_r(v225, v186);
											v227 = any(&v226);
											if v227 {
												v230 = fla((cx.fp as u64).wrapping_add(3072), 24);
												v231 = fla((cx.fp as u64).wrapping_add(7168), 24);
												zrob((cx.fp as u64).wrapping_add(7168), &v226, 24);
												v233 = (((a0 as u64)) as *const u64).read_unaligned();
												{ let i = words1(iota(0)); stj_u64(v226, splat64(v233 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v235 = fla((cx.fp as u64).wrapping_add(7176), 24);
												v236 = (((v191 as u64)) as *const u64).read_unaligned();
												v237 = (((v191 as u64)) as *const u64).read_unaligned();
												v238 = i22de980cbe6a013b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v226, v236, v193, v237, v200);
												{ let i = words1(iota(0)); stj_u32(v226, v238, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v240 = fla((cx.fp as u64).wrapping_add(7180), 24);
												v241 = (((v191 as u64)) as *const u64).read_unaligned();
												v242 = (((v191 as u64)) as *const u64).read_unaligned();
												v243 = iac998899706940dc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v226, v241, v193, v242, v200);
												{ let i = words1(iota(0)); stj_u32(v226, v243, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v245 = fla((cx.fp as u64).wrapping_add(7184), 24);
												{ let i = words1(iota(0)); stj_u8(v226, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
												v247 = fla((cx.fp as u64).wrapping_add(8192), 24);
												cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7168), &v226, 24);
												v249 = fla((cx.fp as u64).wrapping_add(4608), 24);
												cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(8192), &v226, 24);
												v251 = id5db50b9e03ba3bd(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v226, v230, v249);
												v253 = ceq_r(v251, splat(4294967295u32 as u32));
												v254 = and_r(v226, v253);
												v255 = orr_r(v224, v254);
												v256 = bic_r(v226, v255);
												v257 = bic_r(v256, v186);
												v258 = any(&v257);
												if v258 {
													(v266, v267, v268) = (v257, v196, splat(if false { u32::MAX } else { 0 }));
													'l43: loop {
														'b50: {
															v269 = any(&v266);
															if v269 {
																v277 = clt_r(v267, v200);
																v280 = and_r(v277, ceq_r(v268, R([vdupq_n_u32(0); 1])));
																v281 = and_r(v266, v280);
																v282 = any(&v281);
																if v282 {
																	'b55: {
																		v285 = (((v211 as u64)) as *const u64).read_unaligned();
																		v286 = (((v191 as u64)) as *const u64).read_unaligned();
																		v287 = (((v191 as u64)) as *const u64).read_unaligned();
																		v288 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v281, v286, v193, v287, v267);
																		v290 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v288));
																		v293 = ld_u32((0u64.wrapping_add((v285 as u64))) as *const u8, ix_on(v281, v290), 1);
																		v295 = ceq_r(and_r(v293, splat(65535u32 as u32)), splat(42u32 as u32));
																		v296 = v295;
																		v297 = and_r(v281, v296);
																		v298 = any(&v297);
																		if v298 {
																			v301 = a0.wrapping_add(16u64);
																			v302 = (((v301 as u64)) as *const u64).read_unaligned();
																			v304 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v267));
																			v307 = ld_u32((0u64.wrapping_add((v302 as u64))) as *const u8, ix_on(v297, v304), 1);
																			v308 = cat_w(v307, R([vdupq_n_u32(0); 1]));
																			v309 = (((v301 as u64)) as *const u64).read_unaligned();
																			v311 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v200));
																			v314 = ld_u32((0u64.wrapping_add((v309 as u64))) as *const u8, ix_on(v297, v311), 1);
																			v317 = bsl_r(v297, eq64(v308, cat_w(v314, R([vdupq_n_u32(0); 1]))), v295);
																			v320 = v317;
																			break 'b55;
																		} else {
																			v320 = v295;
																			break 'b55;
																		}
																	}
																	v321 = bsl_r(v281, v320, v268);
																	v322 = bic_r(v281, v186);
																	v323 = any(&v322);
																	if v323 {
																		v325 = add_r(v267, splat(1u32 as u32));
																		(v266, v267, v268) = (v322, v325, v321);
																		continue 'l43;
																	} else {
																		v271 = v321;
																		break 'b50;
																	}
																} else {
																	v271 = v268;
																	break 'b50;
																}
															} else {
																v271 = v268;
																break 'b50;
															}
														}
														v273 = ceq_r(v271, R([vdupq_n_u32(0); 1]));
														v274 = and_r(v257, v273);
														v275 = any(&v274);
														if v275 {
															v329 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
															v330 = cat_w(a2, R([vdupq_n_u32(0); 1]));
															v331 = sx64(a3);
															v332 = ((-1i64 as i32) as i64);
															v334 = cat_w(add_r(v49, v251), R([vdupq_n_u32(0); 1]));
															i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v274, a1, 2u32, splat64(v329 as u64), v330, v331, splat64(v332 as u64), v334, cat_w(v200, R([vdupq_n_u32(0); 1])));
															break 'b42;
														} else {
															break 'b42;
														}
													}
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										}
										v261 = bic_r(v207, v186);
										v262 = any(&v261);
										if v262 {
											v339 = add_r(v200, splat(1u32 as u32));
											(v199, v200) = (v261, v339);
											continue 'l32;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v203 = bsl_r(v187, splat(4294967295u32 as u32), v185);
							v119 = v203;
							break 'b18;
						}
					} else {
						v119 = v185;
						break 'b18;
					}
				} else {
					v119 = v166;
					break 'b18;
				}
			} else {
				v119 = v130;
				break 'b18;
			}
		} else {
			v119 = splat(v109 as u32);
			break 'b18;
		}
	}
	return v119;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb39f4477f1b0bde(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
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

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb60ba3b740675e4(cx: Cx) {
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
	iec1bb1d08edee67c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb9a3603d09b9052(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_pattern_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idba57b2a73374499(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbecd188e407360f(cx: Cx) {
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
	ie7c5021fe3d62351(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc693c7502e4a76e(cx: Cx) {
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
	i97cc6cdad8c0fab0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc7fbdfe5387415a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `tr_spec`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc8a386de00afdc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: bool;
	let mut v36: u32;
	let mut v49: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v112: u32;
	let mut v91: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v129: bool;
	let mut v145: u32;
	let mut v506: u32;
	let mut v516: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v527: u32;
	let mut v152: u32;
	let mut v216: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v159: u32;
	let mut v160: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v537: u32;
	let mut v545: u32;
	let mut v197: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v171: u32;
	let mut v229: u32;
	let mut v169: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v230: bool;
	let mut v176: u32;
	let mut v227: u32;
	let mut v257: bool;
	let mut v254: bool;
	let mut v238: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v247: u32;
	let mut v248: u32;
	let mut v249: bool;
	let mut v308: bool;
	let mut v302: u8;
	let mut v303: u32;
	let mut v305: bool;
	let mut v267: bool;
	let mut v268: u32;
	let mut v274: u8;
	let mut v276: bool;
	let mut v277: u32;
	let mut v322: bool;
	let mut v320: bool;
	let mut v326: bool;
	let mut v329: bool;
	let mut v279: u32;
	let mut v283: bool;
	let mut v310: u32;
	let mut v311: bool;
	let mut v286: bool;
	let mut v289: bool;
	let mut v313: u32;
	let mut v316: u32;
	let mut v318: bool;
	let mut v336: u32;
	let mut v338: bool;
	let mut v341: bool;
	let mut v429: bool;
	let mut v353: bool;
	let mut v350: bool;
	let mut v437: u32;
	let mut v445: u32;
	let mut v356: bool;
	let mut v359: bool;
	let mut v392: bool;
	let mut v455: u32;
	let mut v456: u32;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: bool;
	let mut v402: u8;
	let mut v403: u32;
	let mut v405: bool;
	let mut v408: u32;
	let mut v468: u32;
	let mut v495: u64;
	let mut v363: bool;
	let mut v364: u32;
	let mut v371: u8;
	let mut v373: bool;
	let mut v374: u32;
	let mut v411: bool;
	let mut v474: u64;
	let mut v477: u32;
	let mut v502: u32;
	let mut v415: bool;
	let mut v418: bool;
	let mut v480: u32;
	let mut v376: u32;
	let mut v380: bool;
	let mut v383: bool;
	let mut v386: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v26 = 0u32;
	'l1: loop {
		'b6: {
			v27 = (v26 as u64);
			v28 = a3.wrapping_add(v27);
			v30 = (((a0.wrapping_add(v27) as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v30);
			v32 = any(&v6);
			if v32 {
				v36 = v26.wrapping_add(4u32);
				if v32 {
					if ((v36 < 128u32)) {
						v26 = v36;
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
		'b11: {
			if ((a2 == 0u32)) {
				v49 = true;
				break 'b11;
			} else {
				'b15: {
					v46 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v46)) {
						(v51, v52) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v54 = 64u32.wrapping_add(v51.wrapping_mul(16u32));
								v57 = (((a0.wrapping_add(((v54 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v57 & 1u32)) != 0u32)) {
									v65 = v52;
									break 'b20;
								} else {
									v69 = 0u32;
									'l21: loop {
										'b33: {
											v74 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v69) as u64)));
											v78 = (((a0.wrapping_add(((v54.wrapping_add(v69) as u64))) as u64)) as *const u32).read_unaligned();
											(((v74 as u64)) as *mut u32).write_unaligned(v78);
											if v32 {
												v83 = v69.wrapping_add(4u32);
												if v32 {
													if ((v83 < 16u32)) {
														v69 = v83;
														continue 'l21;
													} else {
														break 'b33;
													}
												} else {
													break 'b33;
												}
											} else {
												break 'b33;
											}
										}
										v81 = v52.wrapping_add(1u32);
										v65 = v81;
										break 'b20;
									}
								}
							}
							if v32 {
								v91 = v51.wrapping_add(1u32);
								if v32 {
									if ((v91 < v46)) {
										(v51, v52) = (v91, v65);
										continue 'l14;
									} else {
										v61 = v65;
										break 'b15;
									}
								} else {
									v61 = v65;
									break 'b15;
								}
							} else {
								v61 = v65;
								break 'b15;
							}
						}
					} else {
						v61 = 0u32;
						break 'b15;
					}
				}
				if v32 {
					'b28: {
						v100 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v102 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v104 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v106 != 0u32)) {
							v112 = 1u32;
							break 'b28;
						} else {
							v112 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v32 {
							(v114, v115, v116) = (16u32, v61, true);
							'l40: loop {
								'b47: {
									if v32 {
										(v123, v124, v125, v126, v127, v128) = (v6, v12, 0u32, 0u32, v115, v116);
										'l46: loop {
											'b59: {
												v129 = any(&v123);
												if v129 {
													if ((0u32 < v102)) {
														(v136, v137) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v139 = v100.wrapping_add(8u32.wrapping_mul(v136));
																v142 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v142 != a2)) {
																	v152 = v137;
																	break 'b77;
																} else {
																	if v129 {
																		'b101: {
																			v159 = (((a1.wrapping_add(((v139.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v160 = v159.wrapping_shr(16u32 as u32);
																			if v129 {
																				(v165, v166) = (0u32, 0u32);
																				'l100: loop {
																					v169 = v166.wrapping_add(((v160.wrapping_shr(v165 as u32) & 1u32)));
																					if v129 {
																						v176 = v165.wrapping_add(1u32);
																						if v129 {
																							if ((v176 < 32u32)) {
																								(v165, v166) = (v176, v169);
																								continue 'l100;
																							} else {
																								v171 = v169;
																								break 'b101;
																							}
																						} else {
																							v171 = v169;
																							break 'b101;
																						}
																					} else {
																						v171 = v169;
																						break 'b101;
																					}
																				}
																			} else {
																				v171 = 0u32;
																				break 'b101;
																			}
																		}
																		if ((v171 == v114)) {
																			'b129: {
																				if ((v125 == 0u32)) {
																					break 'b129;
																				} else {
																					if ((v160 > v126)) {
																						break 'b129;
																					} else {
																						v152 = v137;
																						break 'b77;
																					}
																				}
																			}
																			if ((v137 == 4294967295u32)) {
																				v152 = v160;
																				break 'b77;
																			} else {
																				if ((v160 < v137)) {
																					v152 = v160;
																					break 'b77;
																				} else {
																					v152 = v137;
																					break 'b77;
																				}
																			}
																		} else {
																			v152 = v137;
																			break 'b77;
																		}
																	} else {
																		v152 = v137;
																		break 'b77;
																	}
																}
															}
															if v129 {
																v197 = v136.wrapping_add(1u32);
																if v129 {
																	if ((v197 < v102)) {
																		(v136, v137) = (v197, v152);
																		continue 'l63;
																	} else {
																		v145 = v152;
																		break 'b59;
																	}
																} else {
																	v145 = v152;
																	break 'b59;
																}
															} else {
																v145 = v152;
																break 'b59;
															}
														}
													} else {
														v145 = 4294967295u32;
														break 'b59;
													}
												} else {
													v145 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v129 {
													if ((v145 == 4294967295u32)) {
														v216 = orr_r(v124, v123);
														(v208, v209, v210, v211, v212) = (v216, v125, v126, v127, v128);
														break 'b74;
													} else {
														if v129 {
															'b104: {
																v219 = if any(&v123) { 1u32 } else { v125 };
																v220 = if any(&v123) { v145 } else { v126 };
																if v129 {
																	if ((0u32.wrapping_add(v112) < v104)) {
																		(v223, v224) = (0u32, v112);
																		'l115: loop {
																			v227 = v224.wrapping_add(((v145.wrapping_shr(v223 as u32) & 1u32)));
																			if v129 {
																				v238 = v223.wrapping_add(1u32);
																				if v129 {
																					if ((v238.wrapping_add(v112) < v104)) {
																						(v223, v224) = (v238, v227);
																						continue 'l115;
																					} else {
																						v229 = v227;
																						break 'b104;
																					}
																				} else {
																					v229 = v227;
																					break 'b104;
																				}
																			} else {
																				v229 = v227;
																				break 'b104;
																			}
																		}
																	} else {
																		v229 = v112;
																		break 'b104;
																	}
																} else {
																	v229 = v112;
																	break 'b104;
																}
															}
															'b126: {
																v230 = (v229 <= v104);
																if v129 {
																	'b134: {
																		v257 = (0u32.wrapping_add(v112) < v104);
																		if v257 {
																			v260 = if any(&v123) { v230 } else { v257 };
																			v263 = v260;
																			break 'b134;
																		} else {
																			v263 = v257;
																			break 'b134;
																		}
																	}
																	if v263 {
																		(v247, v248, v249) = (0u32, 0u32, v230);
																		'l147: loop {
																			'b155: {
																				if ((((v145.wrapping_shr(v247 as u32) & 1u32)) == 0u32)) {
																					(v267, v268) = (v249, v248);
																					break 'b155;
																				} else {
																					v274 = (((a3.wrapping_add(((48u32.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
																					v276 = (((v274 as u32)) == v247);
																					v277 = v248.wrapping_add(1u32);
																					(v267, v268) = (v276, v277);
																					break 'b155;
																				}
																			}
																			if v129 {
																				v279 = v247.wrapping_add(1u32);
																				if v129 {
																					'b175: {
																						v283 = (v279.wrapping_add(v112) < v104);
																						if v283 {
																							v286 = if any(&v123) { v267 } else { v283 };
																							v289 = v286;
																							break 'b175;
																						} else {
																							v289 = v283;
																							break 'b175;
																						}
																					}
																					if v289 {
																						(v247, v248, v249) = (v279, v268, v267);
																						continue 'l147;
																					} else {
																						v254 = v267;
																						break 'b126;
																					}
																				} else {
																					v254 = v267;
																					break 'b126;
																				}
																			} else {
																				v254 = v267;
																				break 'b126;
																			}
																		}
																	} else {
																		v254 = v230;
																		break 'b126;
																	}
																} else {
																	v254 = v230;
																	break 'b126;
																}
															}
															if v129 {
																'b150: {
																	if v254 {
																		if ((v112 != 0u32)) {
																			v302 = (((a3.wrapping_add(((48u32.wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v303 = (v302 as u32);
																			v305 = (v303 == v104.wrapping_sub(1u32));
																			v308 = v305;
																			break 'b150;
																		} else {
																			v308 = v254;
																			break 'b150;
																		}
																	} else {
																		v308 = v254;
																		break 'b150;
																	}
																}
																'b158: {
																	if v129 {
																		'b161: {
																			v322 = (0u32 < v127);
																			if v322 {
																				v326 = if any(&v123) { ((!v308)) } else { v322 };
																				v329 = v326;
																				break 'b161;
																			} else {
																				v329 = v322;
																				break 'b161;
																			}
																		}
																		if v329 {
																			(v310, v311) = (0u32, v308);
																			'l172: loop {
																				'b182: {
																					v313 = 64u32.wrapping_add(v310.wrapping_mul(16u32));
																					v316 = (((a3.wrapping_add(((v313 as u64))) as u64)) as *const u32).read_unaligned();
																					v318 = (((v316 & 1u32)) != 0u32);
																					if v318 {
																						v336 = (((a3.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v338 = if any(&v123) { ((v336 >= v229)) } else { v318 };
																						v341 = v338;
																						break 'b182;
																					} else {
																						v341 = v318;
																						break 'b182;
																					}
																				}
																				'b192: {
																					if v129 {
																						'b195: {
																							v353 = (0u32.wrapping_add(v112) < v104);
																							if v353 {
																								v356 = if any(&v123) { v341 } else { v353 };
																								v359 = v356;
																								break 'b195;
																							} else {
																								v359 = v353;
																								break 'b195;
																							}
																						}
																						if v359 {
																							(v343, v344, v345) = (0u32, 0u32, v341);
																							'l209: loop {
																								'b226: {
																									if ((((v145.wrapping_shr(v343 as u32) & 1u32)) == 0u32)) {
																										(v363, v364) = (v345, v344);
																										break 'b226;
																									} else {
																										v371 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v344) as u64))) as u64)) as *const u8).read_unaligned();
																										v373 = (((v371 as u32)) == v343);
																										v374 = v344.wrapping_add(1u32);
																										(v363, v364) = (v373, v374);
																										break 'b226;
																									}
																								}
																								if v129 {
																									v376 = v343.wrapping_add(1u32);
																									if v129 {
																										'b244: {
																											v380 = (v376.wrapping_add(v112) < v104);
																											if v380 {
																												v383 = if any(&v123) { v363 } else { v380 };
																												v386 = v383;
																												break 'b244;
																											} else {
																												v386 = v380;
																												break 'b244;
																											}
																										}
																										if v386 {
																											(v343, v344, v345) = (v376, v364, v363);
																											continue 'l209;
																										} else {
																											v350 = v363;
																											break 'b192;
																										}
																									} else {
																										v350 = v363;
																										break 'b192;
																									}
																								} else {
																									v350 = v363;
																									break 'b192;
																								}
																							}
																						} else {
																							v350 = v341;
																							break 'b192;
																						}
																					} else {
																						v350 = v341;
																						break 'b192;
																					}
																				}
																				'b205: {
																					if v129 {
																						if v350 {
																							if ((v112 != 0u32)) {
																								v402 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v403 = (v402 as u32);
																								v405 = (v403 == v104.wrapping_sub(1u32));
																								v392 = v405;
																								break 'b205;
																							} else {
																								v392 = v350;
																								break 'b205;
																							}
																						} else {
																							v392 = v350;
																							break 'b205;
																						}
																					} else {
																						v392 = v311;
																						break 'b205;
																					}
																				}
																				if v129 {
																					v408 = v310.wrapping_add(1u32);
																					if v129 {
																						'b233: {
																							v411 = (v408 < v127);
																							if v411 {
																								v415 = if any(&v123) { ((!v392)) } else { v411 };
																								v418 = v415;
																								break 'b233;
																							} else {
																								v418 = v411;
																								break 'b233;
																							}
																						}
																						if v418 {
																							(v310, v311) = (v408, v392);
																							continue 'l172;
																						} else {
																							v320 = v392;
																							break 'b158;
																						}
																					} else {
																						v320 = v392;
																						break 'b158;
																					}
																				} else {
																					v320 = v392;
																					break 'b158;
																				}
																			}
																		} else {
																			v320 = v308;
																			break 'b158;
																		}
																	} else {
																		v320 = v308;
																		break 'b158;
																	}
																}
																if v129 {
																	if v320 {
																		(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																		break 'b74;
																	} else {
																		if v129 {
																			'b183: {
																				if ((v127 == 4u32)) {
																					break 'b183;
																				} else {
																					if ((v229 > 8u32)) {
																						break 'b183;
																					} else {
																						if v129 {
																							'b200: {
																								v437 = 64u32.wrapping_add(v127.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v437 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v437.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v229);
																								v445 = v437.wrapping_add(8u32);
																								(((a3.wrapping_add(((v445 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v437.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v129 {
																									if ((0u32.wrapping_add(v112) < v104)) {
																										(v455, v456) = (0u32, 0u32);
																										'l206: loop {
																											'b222: {
																												if ((((v145.wrapping_shr(v455 as u32) & 1u32)) == 0u32)) {
																													v468 = v456;
																													break 'b222;
																												} else {
																													if v129 {
																														v474 = a3.wrapping_add(((v445.wrapping_add(v456) as u64)));
																														(((v474 as u64)) as *mut u8).write_unaligned(((v455 as u8)));
																														v477 = v456.wrapping_add(1u32);
																														v468 = v477;
																														break 'b222;
																													} else {
																														v468 = v456;
																														break 'b222;
																													}
																												}
																											}
																											if v129 {
																												v480 = v455.wrapping_add(1u32);
																												if v129 {
																													if ((v480.wrapping_add(v112) < v104)) {
																														(v455, v456) = (v480, v468);
																														continue 'l206;
																													} else {
																														break 'b200;
																													}
																												} else {
																													break 'b200;
																												}
																											} else {
																												break 'b200;
																											}
																										}
																									} else {
																										break 'b200;
																									}
																								} else {
																									break 'b200;
																								}
																							}
																							if v129 {
																								'b225: {
																									if ((v112 != 0u32)) {
																										v495 = a3.wrapping_add(((v445.wrapping_add(v229).wrapping_sub(1u32) as u64)));
																										(((v495 as u64)) as *mut u8).write_unaligned(((v104.wrapping_sub(1u32) as u8)));
																										break 'b225;
																									} else {
																										break 'b225;
																									}
																								}
																								v502 = if any(&v123) { v127.wrapping_add(1u32) } else { v127 };
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v502, v128);
																								break 'b74;
																							} else {
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																								break 'b74;
																							}
																						} else {
																							(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																							break 'b74;
																						}
																					}
																				}
																			}
																			v429 = if any(&v123) { false } else { v128 };
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v429);
																			break 'b74;
																		} else {
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																			break 'b74;
																		}
																	}
																} else {
																	(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																	break 'b74;
																}
															} else {
																(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																break 'b74;
															}
														} else {
															(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
															break 'b74;
														}
													}
												} else {
													(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
													break 'b74;
												}
											}
											v213 = bic_r(v123, v208);
											v214 = any(&v213);
											if v214 {
												(v123, v124, v125, v126, v127, v128) = (v213, v208, v209, v210, v211, v212);
												continue 'l46;
											} else {
												(v131, v132) = (v211, v212);
												break 'b47;
											}
										}
									} else {
										(v131, v132) = (v115, v116);
										break 'b47;
									}
								}
								if v32 {
									v506 = v114.wrapping_sub(1u32);
									if v32 {
										if ((v506 >= 1u32)) {
											(v114, v115, v116) = (v506, v131, v132);
											continue 'l40;
										} else {
											(v118, v119) = (v131, v132);
											break 'b41;
										}
									} else {
										(v118, v119) = (v131, v132);
										break 'b41;
									}
								} else {
									(v118, v119) = (v131, v132);
									break 'b41;
								}
							}
						} else {
							(v118, v119) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b56: {
							if v32 {
								if ((v118 < 4u32)) {
									v516 = v118;
									'l62: loop {
										'b76: {
											if v32 {
												v527 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v516.wrapping_mul(16u32)).wrapping_add(v527) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v537 = v527.wrapping_add(4u32);
														if v32 {
															if ((v537 < 16u32)) {
																v527 = v537;
																continue 'l75;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
											} else {
												break 'b76;
											}
										}
										if v32 {
											v545 = v516.wrapping_add(1u32);
											if v32 {
												if ((v545 < 4u32)) {
													v516 = v545;
													continue 'l62;
												} else {
													break 'b56;
												}
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									}
								} else {
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v118);
						v49 = v119;
						break 'b11;
					} else {
						v49 = v23;
						break 'b11;
					}
				} else {
					v49 = v23;
					break 'b11;
				}
			}
		}
		return v49;
	}
}

/// `po_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idccd83978d1e1f8c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: u64) {
	let mut v8: R<1>;
	let mut v25: R<1>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v151: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v278: bool;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v280: R<1>;
	let mut v196: u32;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v316: u32;
	let mut v319: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v324: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 1]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words1(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			{ let i = words1(v86); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = fla((cx.fp as u64).wrapping_add(10240), 64);
			v97 = fla((cx.fp as u64).wrapping_add(12288), 64);
			i258750c5c8da65c8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, a3, a2, a5, v47);
			v99 = fla((cx.fp as u64).wrapping_add(31232), 64);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v93, 64);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v53, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 1]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v119 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v121 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words1(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v125 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(16128)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v127 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(16384)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v129 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(16640)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v131 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(16896)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v133 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(17152)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v135 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(17408)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v137 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(17664)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			v139 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((cx.fp as u64).wrapping_add(17920)) as *mut u32).add(16 * r), v.0[r], v93.0[r]); } }
			if ((a6 != 0u64)) {
				ibdac0399b69f90a1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = ie0e011d5d777a166(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v119, v133, splat64(a2 as u64), false, v127);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = ie0e011d5d777a166(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v121, v135, splat64(a2 as u64), false, v129);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 1]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 1])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						ib9e25adeb2ae4e5d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, a2, v49);
						{ let i = words1(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v196 = 3u32;
						break 'b20;
					} else {
						v196 = v32;
						break 'b20;
					}
				}
				v197 = any(&v189);
				if v197 {
					'b30: {
						v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(16 * r))));
						v200 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(16 * r))));
						v202 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v203 = clt_r(v199, v201);
						v204 = ceq_r(v199, v201);
						v208 = orr_r(v203, and_r(v204, lt64(v200, v202)));
						v209 = bic_r(v189, v208);
						v210 = bsl_r(v209, splat(0u32 as u32), splat(1u32 as u32));
						v211 = and_r(v189, v208);
						v212 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v213 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v214 = bsl_w(v209, v213, v212);
						v215 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(16 * r))));
						v216 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(16 * r))));
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v228 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v222, shr64(v226, (16u64 as u32) % 64), v116);
							v230 = bsl_r(v222, ge64(v228, splat64(250u64 as u64)), v220);
							v233 = v230;
							break 'b30;
						} else {
							v233 = v220;
							break 'b30;
						}
					}
					'b33: {
						v234 = v233;
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v240 = ie8aa024cffb9f427(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v241 = bsl_r(v235, v240, v233);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v233;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v189, v245);
						v247 = any(&v246);
						if v247 {
							v249 = ie0e011d5d777a166(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v123, v137, splat64(a2 as u64), false, v131);
							v250 = bsl_r(v246, v249, v244);
							v253 = v250;
							break 'b36;
						} else {
							v253 = v244;
							break 'b36;
						}
					}
					'b39: {
						v254 = v253;
						v255 = and_r(v189, v254);
						v256 = any(&v255);
						if v256 {
							v258 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(16 * r))));
							v259 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
							v260 = clt_r(v258, v217);
							v261 = ceq_r(v258, v217);
							v265 = bsl_r(v255, orr_r(v260, and_r(v261, lt64(v259, v214))), v253);
							v268 = v265;
							break 'b39;
						} else {
							v268 = v253;
							break 'b39;
						}
					}
					v269 = v268;
					v270 = and_r(v189, v269);
					v271 = bsl_r(v270, splat(2u32 as u32), v210);
					v272 = bsl_r(v270, splat(5u32 as u32), v219);
					v273 = ie0e011d5d777a166(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, splat64(a0 as u64), v96, v107, v271, v117, v139, splat64(a2 as u64), true, v125);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
		v155 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		{ let i = words1(v152); stj_u64(v93, shr64(v155, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
		v161 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		{ let i = words1(v158); stj_u64(v93, shr64(v161, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
		v171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(16 * r))));
		{ let i = words1(v168); stj_u32(v93, v171, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 1])));
		v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v173), 1);
		v177 = add_r(v47, splat(48u32 as u32));
		(v275, v276, v277) = (v93, 0u32, v177);
		'l11: loop {
			'b19: {
				v278 = any(&v275);
				if v278 {
					v293 = add_r(v47, splat(24u32 as u32));
					v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v275, v293), 1);
					v298 = clt_r(splat(v276 as u32), v296);
					v299 = and_r(v275, v298);
					v300 = any(&v299);
					if v300 {
						v303 = add_r(v277, splat(8u32 as u32));
						v306 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v299, v303), 1);
						v311 = bsl_r(v299, add_r(v277, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v306)))), v277);
						v312 = bic_r(v299, v92);
						v313 = any(&v312);
						if v313 {
							v316 = v276.wrapping_add(1u32);
							(v275, v276, v277) = (v312, v316, v311);
							continue 'l11;
						} else {
							v280 = v311;
							break 'b19;
						}
					} else {
						v280 = v277;
						break 'b19;
					}
				} else {
					v280 = v277;
					break 'b19;
				}
			}
			'b27: {
				v281 = add_r(v280, splat(12u32 as u32));
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 1])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = iefcb42cd32369fa2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v319 = iefcb42cd32369fa2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words1(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words1(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v324 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words1(v281); stj_u32(v93, orr_r(v324, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idce8ee2391806cb3(cx: Cx) {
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
	id9fe3556a97d0d0b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd738865c6f540b5(cx: Cx) {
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
	iab92dfacac0b5d46(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd97d1f0c5400a2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i5b838c8da52dc11e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddb4f9af28ff2f9f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: i32;
	let mut v15: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: bool;
	let mut v25: R<1>;
	let mut v30: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = 0i32;
		v15 = false;
		v16 = 0u32;
		v18 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v19 = i185b68c7ec02a4e8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v19)) {
			v25 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v18 == 4294967295u32)) {
					v30 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v28 = i1d7bb4d8a90652ba(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v18);
					v30 = v28;
					break 'b6;
				}
			}
			(v32, v33, v34, v35, v36) = (v3, splat(a1 as u32), splat(v16 as u32), splat(if v15 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v37 = any(&v32);
					if v37 {
						v43 = cne_r(v33, splat(a2 as u32));
						v44 = and_r(v32, v43);
						v45 = any(&v44);
						if v45 {
							'b15: {
								v48 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v49 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v44, a0, v33);
								v51 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v44, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v44, 80);
								v55 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v56 = bsl_r(v44, v55, v34);
								v57 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v44, 80);
								v59 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v60 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v61 = v60;
								v62 = and_r(v44, v61);
								v63 = bic_r(v44, v61);
								v64 = any(&v62);
								if v64 {
									v67 = i92a4ebd1b27b8b2c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v62, v57, splat64(a3 as u64), splat(a4 as u32));
									v69 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v67.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v72 = v69;
									break 'b15;
								} else {
									v72 = splat(v14 as u32);
									break 'b15;
								}
							}
							'b18: {
								v73 = any(&v63);
								if v73 {
									v75 = i8499cdad2a733b00(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v63, v57, v30, splat(a4 as u32));
									v77 = bsl_r(v63, and_r(v75, splat(1)), v72);
									v80 = v77;
									break 'b18;
								} else {
									v80 = v72;
									break 'b18;
								}
							}
							v82 = cne_r(v80, R([vdupq_n_u32(0); 1]));
							v83 = and_r(v44, v82);
							v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v35);
							v85 = orr_r(v36, v83);
							v86 = bic_r(v44, v85);
							v87 = bsl_r(v86, v56, v33);
							(v32, v33, v34, v35, v36) = (v86, v87, v56, v84, v85);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v39 = bic_r(v3, v36);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v35);
				v25 = v40;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddb7cb097bd357de(cx: Cx) {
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
	i8d3a75e2fc4b5666(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide32142bb6bfe12b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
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

