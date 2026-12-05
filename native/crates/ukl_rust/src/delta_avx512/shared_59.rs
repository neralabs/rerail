//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3e85c8e05dae73d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v211: R<2>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v226: bool;
	let mut v218: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v194: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v435: R<2>;
	let mut v440: R<1>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v231: R<1>;
	let mut v233: R<2>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v294: bool;
	let mut v286: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v270: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v339: R<2>;
	let mut v363: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v396: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<2>;
	let mut v401: R<2>;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 15] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((cx.fp as u64).wrapping_add(1024), 24);
			{ let i = words1(iota(0)); stj_u64(v8, a0, |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v37 = fla((cx.fp as u64).wrapping_add(1032), 24);
			{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v39 = fla((cx.fp as u64).wrapping_add(1036), 24);
			{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64).wrapping_add(1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v41 = fla((cx.fp as u64).wrapping_add(1040), 24);
			{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v43 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
					v56 = v55;
					v57 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = ifb657d32b531bdb1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<1, 2>(eor_r(v96, sub64(R([vdupq_n_u32(0); 2]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 2]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
				v118 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, splat64(0u64 as u64), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(v159, v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v170, v35);
											v175 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v194 = bsl_w(v189, add64(v159, splat64(1u64 as u64)), v159);
												(v158, v159, v160, v161) = (v189, v194, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v198 = ceq_r(v56, splat(1u32 as u32));
								v199 = and_r(v139, v198);
								v200 = bic_r(v139, v198);
								v201 = any(&v199);
								if v201 {
									v211 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v199, v35);
									(v220, v221, v222, v223, v224, v225) = (v199, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v226 = any(&v220);
											if v226 {
												v235 = lt64(v221, v117);
												v236 = v235;
												v237 = and_r(v220, v236);
												v238 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v240 = and_r(v235, v238);
												v241 = and_r(v220, v240);
												v242 = any(&v241);
												if v242 {
													'b64: {
														v245 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v241, v35);
														v247 = bsl_w(v241, add64(v222, v245), v222);
														v248 = lt64(splat64(0u64 as u64), v221);
														v250 = and_r(v248, eq64(v245, splat64(0u64 as u64)));
														v253 = orr_r(v250, ge64(v247, splat64(4096u64 as u64)));
														v254 = and_r(v241, v253);
														v255 = bsl_r(v254, splat(if false { u32::MAX } else { 0 }), v223);
														v256 = orr_r(v224, v254);
														v257 = bic_r(v241, v256);
														v258 = any(&v257);
														if v258 {
															v261 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v257, v35);
															v264 = bsl_w(v257, add64(v225, mul64(v261, v261)), v225);
															v267 = v264;
															break 'b64;
														} else {
															v267 = v225;
															break 'b64;
														}
													}
													if v258 {
														v270 = bsl_w(v257, add64(v221, splat64(1u64 as u64)), v221);
														(v220, v221, v222, v223, v224, v225) = (v257, v270, v247, v255, v256, v267);
														continue 'l43;
													} else {
														(v228, v229, v230) = (v256, v255, v267);
														break 'b57;
													}
												} else {
													(v228, v229, v230) = (v224, v223, v225);
													break 'b57;
												}
											} else {
												(v228, v229, v230) = (v224, v223, v225);
												break 'b57;
											}
										}
										v231 = bic_r(v199, v228);
										v233 = bsl_w(v231, v117, v153);
										(v214, v215, v216, v217) = (v229, v228, v233, v230);
										break 'b44;
									}
								} else {
									(v214, v215, v216, v217) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v218 = any(&v200);
							if v218 {
								'b63: {
									v274 = ceq_r(v56, splat(2u32 as u32));
									v275 = and_r(v200, v274);
									v276 = bic_r(v200, v274);
									v277 = any(&v275);
									if v277 {
										(v288, v289, v290, v291, v292, v293) = (v275, splat64(0u64 as u64), v214, v215, v216, v217);
										'l62: loop {
											'b73: {
												v294 = any(&v288);
												if v294 {
													v307 = lt64(v289, v117);
													v308 = v307;
													v309 = and_r(v288, v308);
													v310 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v312 = and_r(v307, v310);
													v313 = and_r(v288, v312);
													v314 = any(&v313);
													if v314 {
														v317 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v313, v35);
														v318 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v313, v35);
														v320 = ge64(v317, splat64(4294967296u64 as u64));
														v321 = and_r(v313, v320);
														v322 = bsl_r(v321, splat(if false { u32::MAX } else { 0 }), v290);
														v323 = orr_r(v291, v321);
														v324 = bic_r(v313, v323);
														v326 = lt64(splat64(0u64 as u64), v318);
														v327 = and_r(v324, v326);
														v331 = bsl_w(v327, add64(v292, splat64(1u64 as u64)), v292);
														v334 = bsl_w(v327, add64(v293, mul64(v318, v318)), v293);
														v335 = any(&v324);
														if v335 {
															v339 = bsl_w(v324, add64(v289, splat64(1u64 as u64)), v289);
															(v288, v289, v290, v291, v292, v293) = (v324, v339, v322, v323, v331, v334);
															continue 'l62;
														} else {
															(v296, v297, v298, v299) = (v323, v322, v331, v334);
															break 'b73;
														}
													} else {
														(v296, v297, v298, v299) = (v291, v290, v292, v293);
														break 'b73;
													}
												} else {
													(v296, v297, v298, v299) = (v291, v290, v292, v293);
													break 'b73;
												}
											}
											v300 = bic_r(v275, v296);
											v302 = lt64(splat64(1024u64 as u64), v117);
											v303 = and_r(v300, v302);
											v304 = bsl_r(v303, splat(if false { u32::MAX } else { 0 }), v297);
											v305 = orr_r(v296, v303);
											(v282, v283, v284, v285) = (v304, v305, v298, v299);
											break 'b63;
										}
									} else {
										(v282, v283, v284, v285) = (v214, v215, v216, v217);
										break 'b63;
									}
								}
								v286 = any(&v276);
								if v286 {
									'b79: {
										v343 = ceq_r(v56, splat(3u32 as u32));
										v344 = and_r(v276, v343);
										v345 = bic_r(v276, v343);
										v346 = any(&v344);
										if v346 {
											(v358, v359, v360, v361, v362) = (v344, splat64(0u64 as u64), splat64(0u64 as u64), v282, v283);
											'l78: loop {
												'b84: {
													v363 = any(&v358);
													if v363 {
														v370 = lt64(v359, v117);
														v371 = v370;
														v372 = and_r(v358, v371);
														v373 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
														v375 = and_r(v370, v373);
														v376 = and_r(v358, v375);
														v377 = any(&v376);
														if v377 {
															'b89: {
																v380 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v35);
																v382 = bsl_w(v376, add64(v360, v380), v360);
																v383 = lt64(splat64(0u64 as u64), v359);
																v385 = and_r(v383, eq64(v380, splat64(0u64 as u64)));
																v388 = orr_r(v385, ge64(v382, splat64(8192u64 as u64)));
																v389 = and_r(v376, v388);
																v390 = bsl_r(v389, splat(if false { u32::MAX } else { 0 }), v361);
																v391 = orr_r(v362, v389);
																v392 = bic_r(v376, v391);
																v393 = any(&v392);
																if v393 {
																	v396 = ibaf3d6824e4ed5d0(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v392, v35);
																	break 'b89;
																} else {
																	break 'b89;
																}
															}
															if v393 {
																v401 = bsl_w(v392, add64(v359, splat64(1u64 as u64)), v359);
																(v358, v359, v360, v361, v362) = (v392, v401, v382, v390, v391);
																continue 'l78;
															} else {
																(v365, v366) = (v391, v390);
																break 'b84;
															}
														} else {
															(v365, v366) = (v362, v361);
															break 'b84;
														}
													} else {
														(v365, v366) = (v362, v361);
														break 'b84;
													}
												}
												v367 = bic_r(v344, v365);
												v368 = any(&v367);
												if v368 {
													v404 = i2a22520c3af79eb6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v367, v79, v80, v57);
													v406 = bsl_w(v367, v404, v284);
													v407 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v367, v57, v57);
													v409 = lt64(v116, v57);
													v410 = bic_r(v367, v409);
													v412 = lt64(v407, v116);
													v413 = bic_r(v410, v412);
													v416 = bsl_w(v367, bsl_w(v410, bsl_w(v413, v116, v407), v57), v285);
													(v351, v352, v353, v354) = (v366, v365, v406, v416);
													break 'b79;
												} else {
													(v351, v352, v353, v354) = (v366, v365, v284, v285);
													break 'b79;
												}
											}
										} else {
											(v351, v352, v353, v354) = (v282, v283, v284, v285);
											break 'b79;
										}
									}
									v355 = bsl_r(v345, splat(if false { u32::MAX } else { 0 }), v351);
									v356 = orr_r(v352, v345);
									(v204, v205, v206, v207) = (v356, v355, v353, v354);
									break 'b40;
								} else {
									(v204, v205, v206, v207) = (v283, v282, v284, v285);
									break 'b40;
								}
							} else {
								(v204, v205, v206, v207) = (v215, v214, v216, v217);
								break 'b40;
							}
						} else {
							(v204, v205, v206, v207) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v208 = bic_r(v123, v204);
					v209 = any(&v208);
					if v209 {
						v419 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v420 = ceq_r(v419, R([vdupq_n_u32(0); 1]));
						v421 = v420;
						v422 = bic_r(v208, v421);
						v423 = ld_u32(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v426 = orr_r(v420, cne_r(v423, a2));
						v427 = and_r(v208, v426);
						v428 = bsl_r(v427, splat(if false { u32::MAX } else { 0 }), v205);
						v429 = orr_r(v204, v427);
						v430 = bic_r(v208, v429);
						v431 = any(&v430);
						if v431 {
							sta_u64(a3, v430, v57);
							v435 = add64(a3, splat64(8u64 as u64));
							sta_u64(v435, v430, v206);
							sta_u64(add64(a3, splat64(16u64 as u64)), v430, v207);
							v440 = bsl_r(v430, splat(if true { u32::MAX } else { 0 }), v428);
							v53 = v440;
							break 'b5;
						} else {
							v53 = v428;
							break 'b5;
						}
					} else {
						v53 = v205;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i91d8217c40bbc59d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `replace_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic41f6bb1e293d9d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v39: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v40: bool;
	let mut v46: bool;
	let mut v48: bool;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v74: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v89: R<1>;
	let mut v78: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v81: R<1>;
	let mut v108: R<1>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v125: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v144: R<1>;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v180: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: u32;
	'b3: {
		v3 = k;
		v18 = 0u32;
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v29 = (v20 as u32);
		v30 = (v22 != 0u32);
		if v30 {
			v39 = 0u32;
			break 'b3;
		} else {
			v34 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v36 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v34 < v36)) {
				v39 = v34;
				break 'b3;
			} else {
				v39 = v36;
				break 'b3;
			}
		}
	}
	'b8: {
		v40 = (v24 != 0u32);
		if v40 {
			v46 = v40;
			break 'b8;
		} else {
			v46 = v30;
			break 'b8;
		}
	}
	'b11: {
		if v46 {
			v48 = (v29 != 4294967295u32);
			v51 = v48;
			break 'b11;
		} else {
			v51 = v46;
			break 'b11;
		}
	}
	'b14: {
		if v51 {
			v53 = i6f9f077f8e7d8dc7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, a0, v29);
			v56 = v53;
			break 'b14;
		} else {
			v56 = splat(0u32 as u32);
			break 'b14;
		}
	}
	(v58, v59, v60) = (v3, a4, splat(0u32 as u32));
	'l15: loop {
		'b20: {
			v61 = any(&v58);
			if v61 {
				v64 = clt_r(v59, v56);
				v65 = and_r(v58, v64);
				v66 = any(&v65);
				if v66 {
					'b25: {
						if v30 {
							v72 = ic43a246d000ac7d2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v65, a0, v29, v59, a2, v26, v22.wrapping_sub(1u32), 0u64, 0u32);
							v76 = v72;
							break 'b25;
						} else {
							v74 = ifa03597979bff3fe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v65, a0, v29, v59, a2, v26, 0u64, 0u32);
							v76 = v74;
							break 'b25;
						}
					}
					v78 = bsl_r(v65, add_r(v60, v76), v60);
					if v66 {
						v81 = bsl_r(v65, add_r(v59, splat(a5 as u32)), v59);
						(v58, v59, v60) = (v65, v81, v78);
						continue 'l15;
					} else {
						(v84, v85, v86) = (v3, a4, v78);
						break 'b20;
					}
				} else {
					(v84, v85, v86) = (v3, a4, v60);
					break 'b20;
				}
			} else {
				(v84, v85, v86) = (v3, a4, v60);
				break 'b20;
			}
		}
		'l20: loop {
			'b28: {
				v87 = any(&v84);
				if v87 {
					v97 = clt_r(v85, splat(v39 as u32));
					v98 = and_r(v84, v97);
					v99 = any(&v98);
					if v99 {
						v102 = i4965a2ae917d6460(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v98, a0, v29, a2, v85, v26, v28, 0u64, 0u32);
						v104 = bsl_r(v98, add_r(v86, v102), v86);
						if v99 {
							v108 = bsl_r(v98, add_r(v85, splat(a5 as u32)), v85);
							(v84, v85, v86) = (v98, v108, v104);
							continue 'l20;
						} else {
							v89 = v104;
							break 'b28;
						}
					} else {
						v89 = v86;
						break 'b28;
					}
				} else {
					v89 = v86;
					break 'b28;
				}
			}
			'b35: {
				v90 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v89, a4, a5, a6);
				v92 = ceq_r(a4, splat(0u32 as u32));
				v93 = and_r(v3, v92);
				v94 = any(&v93);
				if v94 {
					v111 = a7.wrapping_add(0u64);
					v112 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v93, a3, v90);
					(((v111 as u64)) as *mut u32).write_unaligned((words1(v112)[last(&v93)] as u32));
					break 'b35;
				} else {
					break 'b35;
				}
			}
			v118 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(v120, v121, v122) = (v3, splat(0u32 as u32), splat(0u32 as u32));
			'l36: loop {
				'b41: {
					v123 = any(&v120);
					if v123 {
						v129 = clt_r(v121, v56);
						v130 = and_r(v120, v129);
						v131 = any(&v130);
						if v131 {
							'b48: {
								v134 = add_r(v121, a4);
								v136 = clt_r(v134, v56);
								v137 = and_r(v130, v136);
								v138 = bic_r(v130, v136);
								v139 = any(&v137);
								if v139 {
									if v30 {
										v160 = ic43a246d000ac7d2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, v29, v134, a2, v26, v22.wrapping_sub(1u32), 0u64, 0u32);
										v144 = v160;
										break 'b48;
									} else {
										v162 = ifa03597979bff3fe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, v29, v134, a2, v26, 0u64, 0u32);
										v144 = v162;
										break 'b48;
									}
								} else {
									v144 = splat(v18 as u32);
									break 'b48;
								}
							}
							'b56: {
								v145 = bsl_r(v138, splat(0u32 as u32), v144);
								v146 = fla((cx.fp as u64).wrapping_add(10496), 8);
								v147 = fla((cx.fp as u64).wrapping_add(10752), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v130, v145, a4, a5, a6);
								v149 = fla((cx.fp as u64).wrapping_add(14848), 8);
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v130, 8);
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v130, 8);
								v152 = cne_r(v145, splat(0u32 as u32));
								v155 = and_r(v152, splat(if ((v118 != 4294967295u32)) { u32::MAX } else { 0 }));
								v156 = and_r(v130, v155);
								v157 = any(&v156);
								if v157 {
									v164 = add_r(splat(v118 as u32), v122);
									v165 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
									v166 = add_r(v164, v165);
									if v30 {
										v175 = iaf60bd69c0f055b5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v156, a0, v29, v134, a2, v26, v22.wrapping_sub(1u32), a3, v166);
										break 'b56;
									} else {
										v177 = if1fdf0a5c416473b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v156, a0, v29, v134, a2, v26, a3, v166);
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
							v169 = fla((cx.fp as u64).wrapping_add(10500), 8);
							v170 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
							v172 = bsl_r(v130, add_r(v122, v170), v122);
							if v131 {
								v180 = bsl_r(v130, add_r(v121, splat(a5 as u32)), v121);
								(v120, v121, v122) = (v130, v180, v172);
								continue 'l36;
							} else {
								v125 = v172;
								break 'b41;
							}
						} else {
							v125 = v122;
							break 'b41;
						}
					} else {
						v125 = v122;
						break 'b41;
					}
				}
				if ((0u32 < v39)) {
					(v183, v184) = (0u32, v125);
					'l49: loop {
						'b57: {
							v185 = add_r(splat(v183 as u32), a4);
							v187 = clt_r(v185, splat(v39 as u32));
							v188 = and_r(v3, v187);
							v189 = bic_r(v3, v187);
							v190 = any(&v188);
							if v190 {
								v194 = i4965a2ae917d6460(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v188, a0, v29, a2, v185, v26, v28, 0u64, 0u32);
								v197 = v194;
								break 'b57;
							} else {
								v197 = splat(v18 as u32);
								break 'b57;
							}
						}
						'b62: {
							v198 = bsl_r(v189, splat(0u32 as u32), v197);
							v199 = fla((cx.fp as u64).wrapping_add(10496), 8);
							v200 = fla((cx.fp as u64).wrapping_add(10752), 8);
							i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v198, a4, a5, a6);
							v202 = fla((cx.fp as u64).wrapping_add(14848), 8);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
							v205 = cne_r(v198, splat(0u32 as u32));
							v208 = and_r(v205, splat(if ((v118 != 4294967295u32)) { u32::MAX } else { 0 }));
							v209 = and_r(v3, v208);
							v210 = any(&v209);
							if v210 {
								v212 = add_r(splat(v118 as u32), v184);
								v213 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v215 = ifba28fefa966c9f4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v209, a0, v29, a2, v185, v26, v28, a3, add_r(v212, v213));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v218 = fla((cx.fp as u64).wrapping_add(10500), 8);
						v219 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v220 = add_r(v184, v219);
						v221 = any(&v3);
						if v221 {
							v223 = v183.wrapping_add(a5);
							if v221 {
								if ((v223 < v39)) {
									(v183, v184) = (v223, v220);
									continue 'l49;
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
		}
	}
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4395450ff1f4fdd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v161: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v202: u32;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: R<1>;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v345: u64;
	let mut v300: u32;
	let mut v304: R<1>;
	let mut v306: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v315: bool;
	let mut v332: R<1>;
	let mut v317: u32;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v328: R<1>;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = clt_r(v144, splat(v136 as u32));
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b23: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v144), splat(3u32 as u32))));
									v168 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v156, v165), 1);
									v171 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v168.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = id1fcd42635dfde85(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										v179 = v178;
										v180 = and_r(v174, v179);
										v181 = bic_r(v174, v179);
										v182 = and_r(v168, splat(268435455u32 as u32));
										v184 = bsl_r(v180, add_r(v145, v182), v145);
										v186 = bsl_r(v181, add_r(v146, v182), v146);
										v188 = bsl_r(v181, add_r(v147, splat(1u32 as u32)), v147);
										(v191, v192, v193) = (v184, v186, v188);
										break 'b23;
									} else {
										(v191, v192, v193) = (v145, v146, v147);
										break 'b23;
									}
								}
								v194 = bic_r(v156, v124);
								v195 = any(&v194);
								if v195 {
									v198 = bsl_r(v194, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147) = (v194, v198, v191, v192, v193);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v192, v191, v193);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v202 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b28;
							} else {
								v208 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b28;
							}
						}
						v214 = v76.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v139);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
						v225 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v126 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
								v235 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v126 {
										v242 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v242);
										idbb434756ac1e044(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v243, v136, v140, 3u32);
										v246 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v248);
										v251 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v251);
										(v255, v256, v257, v258) = (v125, splat(0u32 as u32), splat(v218 as u32), splat(v213 as u32));
										'l37: loop {
											'b42: {
												v259 = any(&v255);
												if v259 {
													v265 = clt_r(v256, splat(v136 as u32));
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b49: {
															v270 = v134.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v275 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v271 as u32), v256), splat(3u32 as u32))));
															v278 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v266, v275), 1);
															v281 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v278.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v124);
															v285 = any(&v284);
															if v285 {
																'b50: {
																	v288 = id1fcd42635dfde85(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v131, v134, v256, v140);
																	v289 = v288;
																	v290 = and_r(v284, v289);
																	v291 = bic_r(v284, v289);
																	v292 = any(&v290);
																	if v292 {
																		v300 = (((v270 as u64)) as *const u32).read_unaligned();
																		v304 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v300 as u32), v256), splat(3u32 as u32))));
																		v306 = add64(splat64(v134 as u64), cat_w(v304, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v304); stj_u32(v290, orr_r(splat(805306368u32 as u32), v257), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v311 = bsl_r(v290, add_r(v257, and_r(v278, splat(268435455u32 as u32))), v257);
																		v314 = v311;
																		break 'b50;
																	} else {
																		v314 = v257;
																		break 'b50;
																	}
																}
																v315 = any(&v291);
																if v315 {
																	v317 = (((v270 as u64)) as *const u32).read_unaligned();
																	v321 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v317 as u32), v256), splat(3u32 as u32))));
																	v323 = add64(splat64(v134 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v321); stj_u32(v291, orr_r(splat(805306368u32 as u32), v258), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v328 = bsl_r(v291, add_r(v258, and_r(v278, splat(268435455u32 as u32))), v258);
																	(v295, v296) = (v314, v328);
																	break 'b49;
																} else {
																	(v295, v296) = (v314, v258);
																	break 'b49;
																}
															} else {
																(v295, v296) = (v257, v258);
																break 'b49;
															}
														}
														v297 = bic_r(v266, v124);
														v298 = any(&v297);
														if v298 {
															v332 = bsl_r(v297, add_r(v256, splat(1u32 as u32)), v256);
															(v255, v256, v257, v258) = (v297, v332, v295, v296);
															continue 'l37;
														} else {
															(v261, v262) = (v296, v295);
															break 'b42;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b42;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b42;
												}
											}
											if v126 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v125)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v262)[last(&v125)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v343 = v252.wrapping_add(336u64);
												v344 = cat_w(v152, R([vdupq_n_u32(0); 1]));
												v345 = (((v343 as u64)) as *const u64).read_unaligned();
												(((v343 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v345 as u64), v344))[last(&v125)] as u64));
												return ;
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
						}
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

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic43a246d000ac7d2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v71: u64;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v115: u32;
	let mut v117: u64;
	let mut v122: u64;
	let mut v123: i32;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v132: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i7df670743dcc904d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a0, a1, a2);
				v28 = fla((cx.fp as u64).wrapping_add(15616), 80);
				ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a0, v27);
				v30 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v24, 80);
				v32 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, v28, a2, splat(a5 as u32));
				v34 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v36 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v34 < v36)) {
					(v44, v45, v46, v47, v48, v49) = (v24, splat(0u32 as u32), splat(v34 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v44, v45, v46, v47, v48, v49) = (v24, splat(0u32 as u32), splat(v36 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v50 = any(&v44);
					if v50 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b16: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								v63 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v57, a3, v62, 0u32);
								v65 = eq64(v63, v32);
								v66 = and_r(v57, v65);
								v67 = any(&v66);
								if v67 {
									v71 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = mul_r(splat(4u32 as u32), v62);
									v77 = ld_u32((0u64.wrapping_add((v71 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v66, v72), 1);
									v79 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v77.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v80 = and_r(v66, v79);
									v81 = bsl_r(v80, splat(0u32 as u32), v47);
									v82 = orr_r(v48, v80);
									v83 = bic_r(v66, v49);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v49, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b16;
								} else {
									(v88, v89, v90) = (v49, v48, v47);
									break 'b16;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = bic_r(v91, v89);
							v94 = lt64s(v63, v32);
							v95 = and_r(v92, v94);
							v96 = bic_r(v92, v94);
							v98 = bsl_r(v95, add_r(v62, splat(1u32 as u32)), v45);
							v99 = bsl_r(v96, v62, v46);
							(v44, v45, v46, v47, v48, v49) = (v92, v98, v99, v90, v89, v88);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v52 = bic_r(v24, v48);
				v53 = any(&v52);
				if v53 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v53 {
									if ((0u32 < a4)) {
										v108 = 0u32;
										'l25: loop {
											v109 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a1, a2);
											ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v109);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
											v112 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v28, a2, splat(v108 as u32));
											i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a6, a7, v108, v112);
											if v53 {
												v132 = v108.wrapping_add(1u32);
												if v53 {
													if ((v132 < a4)) {
														v108 = v132;
														continue 'l25;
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
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v115 = ((-1i64 as i32) as u32);
							v117 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v122 = a6.wrapping_add(((v117.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64)));
							v123 = (v115 as i32);
							(((v122 as u64)) as *mut i32).write_unaligned(v123);
							i50bcdb8e847c3363(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v52, a6, a7, v123);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v106 = bsl_r(v52, splat(1u32 as u32), v47);
					v40 = v106;
					break 'b5;
				} else {
					v40 = v47;
					break 'b5;
				}
			}
		} else {
			v40 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v40;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4488d9f2a93ea91(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_sketch`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4642178d35fc1b3(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	idf84e9557ae996a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4804b76b7f99a98(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4808fcf921c23ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla((cx.fp as u64).wrapping_add(19968), 168);
				v113 = fla((cx.fp as u64).wrapping_add(25344), 168);
				i8a50c92153a87770(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v100, v53, v67, v70);
				v115 = fla((cx.fp as u64).wrapping_add(49664), 168);
				cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(49664), &v100, 168);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(25344), &v100, 168);
				v118 = (cx.fp as u64).wrapping_add(30720);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v100, v53, v120);
				v122 = (cx.fp as u64).wrapping_add(37120);
				core::ptr::write_bytes((v122 as u64) as *mut u8, 0, 16);
				(((v122 as u64)) as *mut u64).write_unaligned(v121);
				v125 = (cx.fp as u64).wrapping_add(37128);
				v127 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v125 as u64)) as *mut u32).write_unaligned(v127);
				v129 = (cx.fp as u64).wrapping_add(37888);
				core::ptr::copy((v122 as u64) as *const u8, (v129 as u64) as *mut u8, 16);
				v131 = (cx.fp as u64).wrapping_add(31232);
				core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 16);
				core::ptr::copy((v131 as u64) as *const u8, (v118 as u64) as *mut u8, 16);
				v134 = fla((cx.fp as u64).wrapping_add(31744), 56);
				v135 = fla((cx.fp as u64).wrapping_add(33536), 56);
				i41e660b209413dc1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v100, v112, v81);
				v137 = fla((cx.fp as u64).wrapping_add(40448), 56);
				cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(40448), &v100, 56);
				cpyb((cx.fp as u64).wrapping_add(31744), (cx.fp as u64).wrapping_add(33536), &v100, 56);
				v140 = fla((cx.fp as u64).wrapping_add(31792), 56);
				v141 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(31792)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v142 = v141;
				v143 = and_r(v100, v142);
				v144 = any(&v143);
				if v144 {
					v147 = i8fa468d8da4d5f08(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v143, v134);
					v148 = i14a3d20e1ce07a60(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v143, splat64(v118 as u64), v134, v147);
					v149 = bsl_r(v143, v148, splat(0u32 as u32));
					v151 = ceq_r(v149, splat(4294967295u32 as u32));
					v152 = and_r(v143, v151);
					v153 = fla((cx.fp as u64).wrapping_add(31793), 56);
					v154 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(31793)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v155 = v154;
					v156 = bic_r(v152, v155);
					v158 = bsl_r(v152, bsl_r(v156, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v149);
					v161 = v158;
					break 'b13;
				} else {
					v161 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v162 = fla((cx.fp as u64).wrapping_add(31794), 56);
				v163 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(31794)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v164 = v163;
				v165 = and_r(v100, v164);
				v166 = any(&v165);
				if v166 {
					v168 = add64(v134, splat64(24u64 as u64));
					v169 = i8fa468d8da4d5f08(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v165, v168);
					v170 = i14a3d20e1ce07a60(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v165, splat64(v118 as u64), v168, v169);
					v171 = bsl_r(v165, v170, splat(0u32 as u32));
					v173 = ceq_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v165, v173);
					v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
					v178 = v175;
					break 'b16;
				} else {
					v178 = splat(0u32 as u32);
					break 'b16;
				}
			}
			v180 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v100, v53, v180);
			v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v81));
			v184 = cat_w(v183, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v183); stj_u32(v100, v161, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v183); stj_u32(v100, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce09ef4e4ca123(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `parts_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e945a6c6f96531(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v51: u32;
	let mut v148: bool;
	let mut v145: R<1>;
	let mut v54: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v139: u32;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v205: u64;
	let mut v210: u64;
	let mut v65: bool;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v202: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v87: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v131: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	'b3: {
		v4 = k;
		v17 = ceq_r(a2, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v27 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v27)) {
			v31 = 1u32;
			'l6: loop {
				v32 = v31.wrapping_shl(1u32 as u32);
				v33 = any(&v4);
				if v33 {
					if ((v32 < v27)) {
						v31 = v32;
						continue 'l6;
					} else {
						v35 = v32;
						break 'b7;
					}
				} else {
					v35 = v32;
					break 'b7;
				}
			}
		} else {
			v35 = 1u32;
			break 'b7;
		}
	}
	v44 = 2u32;
	'l10: loop {
		'b17: {
			v45 = any(&v4);
			if v45 {
				v48 = ((v44 <= v35));
				if v48 {
					'b24: {
						v51 = v44.wrapping_shr(1u32 as u32);
						if v45 {
							if ((v51 > 0u32)) {
								v54 = v51;
								'l28: loop {
									(v63, v64) = (v4, a2);
									'l35: loop {
										'b43: {
											v65 = any(&v63);
											if v65 {
												v70 = clt_r(v64, splat(v35.checked_div(2u32).unwrap_or(0) as u32));
												v71 = and_r(v63, v70);
												v72 = any(&v71);
												if v72 {
													'b48: {
														v75 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
														v76 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
														v77 = (v54 == v51);
														if v77 {
															v81 = add_r(mul_r(v75, splat(v44 as u32)), v76);
															v87 = v81;
															break 'b48;
														} else {
															v85 = add_r(mul_r(mul_r(v75, splat(2u32 as u32)), splat(v54 as u32)), v76);
															v87 = v85;
															break 'b48;
														}
													}
													'b54: {
														if v77 {
															v92 = sub_r(sub_r(add_r(mul_r(v75, splat(v44 as u32)), splat(v44 as u32)), splat(1u32 as u32)), v76);
															v96 = v92;
															break 'b54;
														} else {
															v94 = add_r(v87, splat(v54 as u32));
															v96 = v94;
															break 'b54;
														}
													}
													'b63: {
														v98 = cge_r(v96, splat(v27 as u32));
														v99 = and_r(v71, v98);
														v100 = bic_r(v71, v99);
														v101 = any(&v100);
														if v101 {
															v104 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v87));
															v106 = add64(splat64(a0 as u64), cat_w(v104, R([vdupq_n_u32(0); 1])));
															v107 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v104), 1);
															v109 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v96));
															v111 = add64(splat64(a0 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
															v112 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v109), 1);
															v114 = lt64s(v112, v107);
															v115 = and_r(v100, v114);
															v116 = any(&v115);
															if v116 {
																{ let i = words1(v104); stj_u64(v115, v112, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words1(v109); stj_u64(v115, v107, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v72 {
														v125 = bsl_r(v71, add_r(v64, splat(a3 as u32)), v64);
														(v63, v64) = (v71, v125);
														continue 'l35;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
										'b49: {
											if v45 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v45 {
											v131 = v54.wrapping_shr(1u32 as u32);
											if v45 {
												if ((v131 > 0u32)) {
													v54 = v131;
													continue 'l28;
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
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					if v45 {
						v139 = v44.wrapping_shl(1u32 as u32);
						v44 = v139;
						continue 'l10;
					} else {
						(v142, v143) = (0u32, splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v142, v143) = (0u32, splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v142, v143) = (0u32, splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v45 {
					v148 = ((v142 < v27));
					if v148 {
						'b36: {
							v151 = add_r(splat(v142 as u32), a2);
							v152 = clt_r(v151, splat(v27 as u32));
							v153 = v152;
							v154 = and_r(v4, v153);
							v155 = bic_r(v4, v153);
							v157 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v151));
							v160 = ld_u64(base_on(&v154, 0u64.wrapping_add((a0 as u64))), ix_on(v154, v157), 1);
							v161 = bsl_w(v155, splat64((0i64 as i64) as u64), v160);
							v162 = ceq_r(v151, splat(0u32 as u32));
							v163 = v162;
							v164 = bic_r(v154, v163);
							v167 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v151, splat(1u32 as u32))));
							v170 = ld_u64(base_on(&v164, 0u64.wrapping_add((a0 as u64))), ix_on(v164, v167), 1);
							v173 = and_r(v152, orr_r(v162, ne64(v170, v161)));
							v174 = fla((cx.fp as u64).wrapping_add(2816), 8);
							v175 = v173;
							v176 = bic_r(v4, v175);
							v177 = bsl_r(v176, splat(0u32 as u32), splat(1u32 as u32));
							v178 = fla((cx.fp as u64).wrapping_add(3072), 8);
							i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v177, a2, a3, a4);
							v180 = fla((cx.fp as u64).wrapping_add(7680), 8);
							cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v4, 8);
							cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v4, 8);
							v184 = and_r(v4, v175);
							v185 = any(&v184);
							if v185 {
								v188 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
								v191 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v143, v188)));
								{ let i = words1(v191); stj_u64(v184, v161, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v197 = fla((cx.fp as u64).wrapping_add(2820), 8);
						v198 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
						v199 = add_r(v143, v198);
						if v45 {
							v202 = v142.wrapping_add(a3);
							(v142, v143) = (v202, v199);
							continue 'l17;
						} else {
							v145 = v199;
							break 'b27;
						}
					} else {
						v145 = v143;
						break 'b27;
					}
				} else {
					v145 = v143;
					break 'b27;
				}
			}
			if v19 {
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v145)), R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				v210 = a0.wrapping_add(328u64);
				(((v210 as u64)) as *mut u64).write_unaligned((l64(cat_w(v145, R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				return v145;
			} else {
				return v145;
			}
		}
	}
}

