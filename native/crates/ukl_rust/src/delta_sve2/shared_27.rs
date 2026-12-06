//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_proposed`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i59a03725a110a9b5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v94: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v179: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v181: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v182: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: u64;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: u64;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v264: R<4>;
	let mut v268: R<4>;
	let mut v276: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a4)[first(&v2) & 7] as u64);
		v30 = eq64(a4, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v2);
				v37 = add64(a0, splat64(176u64 as u64));
				v38 = lda_u64(v37, v2);
				v42 = lda_u32_o(add64(v38, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v43 = i7baeab61bf5819cd(cx, fp.wrapping_add(63488), v2, v36, v42);
				v44 = lda_u64(v37, v2);
				v48 = lda_u32_o(add64(v44, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v50 = and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v51 = fla((fp as u64).wrapping_add(11008), 280);
				v52 = lda_u64(v37, v2);
				v53 = lda_u64(v35, v2);
				v54 = add64(a0, splat64(192u64 as u64));
				v55 = lda_u64(v54, v2);
				v56 = add64(a0, splat64(200u64 as u64));
				v57 = lda_u64(v37, v2);
				v59 = cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]));
				v61 = lda_u32_o(add64(v57, v59), v2);
				v62 = fla((fp as u64).wrapping_add(19968), 280);
				v63 = (l64(v52)[first(&v2) & 7] as u64);
				v65 = eq64(v52, splat64(v63 as u64));
				v66 = bic_r(v2, v65);
				v67 = orr_r(v27, v66);
				v68 = (l64(v53)[first(&v2) & 7] as u64);
				v70 = eq64(v53, splat64(v68 as u64));
				v71 = bic_r(v2, v70);
				v72 = orr_r(v67, v71);
				v73 = (l64(v55)[first(&v2) & 7] as u64);
				v75 = eq64(v55, splat64(v73 as u64));
				v76 = bic_r(v2, v75);
				v77 = orr_r(v72, v76);
				v78 = (l64(v56)[first(&v2) & 7] as u64);
				v80 = eq64(v56, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i2f5e7fc9086cc365(cx, fp.wrapping_add(63488), v2, a0, v52, v53, v55, v56, v61, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v90 = fla((fp as u64).wrapping_add(82432), 280);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(82432), &v2, 280);
					break 'b6;
				} else {
					i972a03339de4165c(cx, fp.wrapping_add(63488), v2, v24, v63, v68, v73, v78, v61, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v94 = fla((fp as u64).wrapping_add(82432), 280);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(82432), &v2, 280);
					break 'b6;
				}
			}
			cpyb((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(19968), &v2, 280);
			v98 = lda_u64(v54, v2);
			v99 = lda_u64(v54, v2);
			v101 = lda_u32_o(add64(v99, splat64(324u64 as u64)), v2);
			v108 = lda_u32_o(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v101, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v110 = i0c01d0451582f2e8(cx, fp.wrapping_add(63488), v2, v51, a1, v43, v50, v108);
			v112 = ceq_r(v110, splat(4294967295u32 as u32));
			v113 = and_r(v2, v112);
			v114 = bic_r(v2, v113);
			v115 = any(&v114);
			if v115 {
				v117 = ceq_r(v50, splat(4u32 as u32));
				v118 = lda_u64(v35, v114);
				v125 = lda_u32_o(add64(v118, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v114);
				v126 = ceq_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v117, v126);
				v129 = and_r(v114, v128);
				v130 = orr_r(v113, v129);
				v131 = bic_r(v114, v130);
				v132 = any(&v131);
				if v132 {
					'b15: {
						v135 = v117;
						v136 = and_r(v131, v135);
						v137 = bic_r(v131, v135);
						v138 = any(&v136);
						if v138 {
							v141 = v126;
							v142 = bic_r(v136, v141);
							v143 = any(&v142);
							if v143 {
								'b19: {
									v156 = fla((fp as u64).wrapping_add(69376), 80);
									v157 = (l64(a0)[first(&v142) & 7] as u64);
									v159 = eq64(a0, splat64(v157 as u64));
									v160 = bic_r(v142, v159);
									v161 = any(&v160);
									if v161 {
										i104bff03d31c4beb(cx, fp.wrapping_add(72704), v142, a0, v125);
										v165 = fla((fp as u64).wrapping_add(81408), 80);
										cpyb((fp as u64).wrapping_add(69376), (fp as u64).wrapping_add(81408), &v142, 80);
										break 'b19;
									} else {
										ibac819690b708a79(cx, fp.wrapping_add(72704), v142, v157, v125);
										v169 = fla((fp as u64).wrapping_add(81408), 80);
										cpyb((fp as u64).wrapping_add(69376), (fp as u64).wrapping_add(81408), &v142, 80);
										break 'b19;
									}
								}
								v173 = ld_u32(((fp as u64).wrapping_add(69376).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v174 = bsl_r(v142, v173, splat(0u32 as u32));
								v146 = v174;
								break 'b15;
							} else {
								v146 = splat(0u32 as u32);
								break 'b15;
							}
						} else {
							v146 = splat(v22 as u32);
							break 'b15;
						}
					}
					v147 = bsl_r(v137, splat(0u32 as u32), v146);
					v148 = fla((fp as u64).wrapping_add(29952), 368);
					v149 = fla((fp as u64).wrapping_add(41728), 4);
					ie70da7ed09c9eab2(cx, fp.wrapping_add(63488), v131, v51, a1, a3, v43, v110);
					v151 = fla((fp as u64).wrapping_add(98304), 368);
					cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(98304), &v131, 368);
					v154 = i90fd02198b238dcc(cx, fp.wrapping_add(63488), v131, v148);
					(v176, v177, v178) = (v131, v154, splat(0u32 as u32));
					'l18: loop {
						'b24: {
							v179 = any(&v176);
							if v179 {
								v185 = cne_r(v177, splat(4294967295u32 as u32));
								v186 = and_r(v176, v185);
								v187 = any(&v186);
								if v187 {
									'b29: {
										v190 = and_r(v186, v135);
										v191 = any(&v190);
										if v191 {
											'b30: {
												v194 = cge_r(v177, v147);
												v195 = v194;
												v196 = bic_r(v190, v195);
												v197 = any(&v196);
												if v197 {
													v207 = i5080c59c9b0d9dc6(cx, fp.wrapping_add(63488), v196, a0, v125, v177);
													v209 = bsl_r(v196, ceq_r(v207, R([vdupq_n_u32(0); 2])), v194);
													v212 = v209;
													break 'b30;
												} else {
													v212 = v194;
													break 'b30;
												}
											}
											v213 = bsl_r(v190, v212, v117);
											v200 = v213;
											break 'b29;
										} else {
											v200 = v117;
											break 'b29;
										}
									}
									'b35: {
										v201 = v200;
										v202 = and_r(v186, v201);
										v203 = bic_r(v186, v202);
										v204 = bic_r(v203, v130);
										v205 = any(&v204);
										if v205 {
											v215 = iae3e6e6217bcac89(cx, fp.wrapping_add(63488), v204, v51, a1, a3, v43, v110, v177);
											v217 = ceq_r(v215, R([vdupq_n_u32(0); 2]));
											v218 = and_r(v204, v217);
											v219 = orr_r(v202, v218);
											v220 = bic_r(v204, v219);
											v221 = bic_r(v220, v130);
											v222 = any(&v221);
											if v222 {
												'b40: {
													v229 = lda_u64(v37, v221);
													v230 = lda_u64(v35, v221);
													v231 = lda_u64(v54, v221);
													v232 = lda_u64(v37, v221);
													v234 = lda_u32(add64(v232, v59), v221);
													v235 = fla((fp as u64).wrapping_add(53760), 280);
													v236 = (l64(a0)[first(&v221) & 7] as u64);
													v238 = eq64(a0, splat64(v236 as u64));
													v239 = bic_r(v221, v238);
													v240 = (l64(v229)[first(&v221) & 7] as u64);
													v242 = eq64(v229, splat64(v240 as u64));
													v243 = bic_r(v221, v242);
													v244 = orr_r(v239, v243);
													v245 = (l64(v230)[first(&v221) & 7] as u64);
													v247 = eq64(v230, splat64(v245 as u64));
													v248 = bic_r(v221, v247);
													v249 = orr_r(v244, v248);
													v250 = (l64(v231)[first(&v221) & 7] as u64);
													v252 = eq64(v231, splat64(v250 as u64));
													v253 = bic_r(v221, v252);
													v254 = orr_r(v249, v253);
													v255 = (l64(v56)[first(&v221) & 7] as u64);
													v257 = eq64(v56, splat64(v255 as u64));
													v258 = bic_r(v221, v257);
													v259 = orr_r(v254, v258);
													v260 = any(&v259);
													if v260 {
														i2f5e7fc9086cc365(cx, fp.wrapping_add(63488), v221, a0, v229, v230, v231, v56, splat(4294967295u32 as u32), a3, v43, v110, v177, v234);
														v264 = fla((fp as u64).wrapping_add(82432), 280);
														cpyb((fp as u64).wrapping_add(53760), (fp as u64).wrapping_add(82432), &v221, 280);
														break 'b40;
													} else {
														iec1f66c7a5ee2811(cx, fp.wrapping_add(63488), v221, v236, v240, v245, v250, v255, splat(4294967295u32 as u32), a3, v43, v110, v177, v234);
														v268 = fla((fp as u64).wrapping_add(82432), 280);
														cpyb((fp as u64).wrapping_add(53760), (fp as u64).wrapping_add(82432), &v221, 280);
														break 'b40;
													}
												}
												v272 = i47242c7b7c371227(cx, fp.wrapping_add(63488), v221, v235, a1, a2, false, a4, add_r(a5, v178));
												v274 = bsl_r(v221, add_r(v178, v272), v178);
												v225 = v274;
												break 'b35;
											} else {
												v225 = v178;
												break 'b35;
											}
										} else {
											v225 = v178;
											break 'b35;
										}
									}
									v226 = bic_r(v186, v130);
									v227 = any(&v226);
									if v227 {
										v276 = i90fd02198b238dcc(cx, fp.wrapping_add(63488), v226, v148);
										(v176, v177, v178) = (v226, v276, v225);
										continue 'l18;
									} else {
										v181 = v225;
										break 'b24;
									}
								} else {
									v181 = v178;
									break 'b24;
								}
							} else {
								v181 = v178;
								break 'b24;
							}
						}
						v182 = bsl_r(v131, v181, splat(0u32 as u32));
						v87 = v182;
						break 'b5;
					}
				} else {
					v87 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v87 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v85 = ie68671a0e58d1374(cx, fp.wrapping_add(0), v2, v24, a1, a2, a3, v28, a5);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i59af39ed290eb325(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v6: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	v6 = k;
	v44 = (fp as u64).wrapping_add(7936);
	v45 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(56832), v6);
	v47 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v47 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v50 = ifdfb7ef6cf0b2619(cx, fp.wrapping_add(56832), v6, a3, a27);
	v52 = ceq_r(v50, splat(4294967295u32 as u32));
	v53 = and_r(v6, v52);
	v54 = bic_r(v6, v53);
	v55 = any(&v54);
	if v55 {
		v57 = (words2(v50)[first(&v54) & 7] as u32);
		v58 = ic93f8619d93b61f5(cx, fp.wrapping_add(56832), v54, a3, v57);
		v60 = lda_u32(add64(a3, splat64(12u64 as u64)), v54);
		v61 = mul_r(v50, v60);
		v64 = add64(splat64(a1 as u64), mul64(cat_w(v61, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v66 = lda_u32(add64(a3, splat64(16u64 as u64)), v54);
		v69 = add64(splat64(a2 as u64), cat_w(mul_r(v50, v66), R([vdupq_n_u32(0); 2])));
		v73 = mul_r(v50, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v75 = mul64(cat_w(v73, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v76 = add64(splat64(a4 as u64), v75);
		v77 = add64(splat64(a5 as u64), v75);
		v79 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v73.0[r], v54.0[r])));
		v80 = cne_r(v79, splat(0u32 as u32));
		v81 = v80;
		v82 = bic_r(v54, v81);
		v84 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v73.0[r], v82.0[r])));
		v87 = orr_r(v80, cne_r(v84, splat(0u32 as u32)));
		v88 = and_r(v54, v87);
		v89 = orr_r(v53, v88);
		v90 = bic_r(v54, v89);
		v91 = any(&v90);
		if v91 {
			v96 = add_r(mul_r(sub_r(splat(a27 as u32), v58), splat(8u32 as u32)), a28);
			v97 = lda_u32(a3, v90);
			v102 = lda_u32_o(add64(v76, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v90);
			v104 = cge_r(v96, v102);
			v105 = and_r(v90, v104);
			v106 = orr_r(v89, v105);
			v107 = bic_r(v90, v106);
			v108 = any(&v107);
			if v108 {
				'b9: {
					v111 = fla((fp as u64).wrapping_add(19968), 216);
					v112 = fla((fp as u64).wrapping_add(26880), 216);
					v113 = (l64(v64)[first(&v107) & 7] as u64);
					v114 = (l64(v69)[first(&v107) & 7] as u64);
					ifdc679a1fedadb90(cx, fp.wrapping_add(56832), v107, v44, v113, v114, false);
					v116 = fla((fp as u64).wrapping_add(76800), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v107, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v107, 216);
					v120 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v121 = fla((fp as u64).wrapping_add(33792), 64);
					v122 = add64(v64, splat64(4u64 as u64));
					v123 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v61.0[r], v107.0[r])));
					v124 = i936ffcc34030fcc5(cx, fp.wrapping_add(56832), v107, v44, v123);
					v125 = fla((fp as u64).wrapping_add(35840), 64);
					v126 = (l64(v124)[first(&v107) & 7] as u64);
					v128 = eq64(v124, splat64(v126 as u64));
					v129 = bic_r(v107, v128);
					v130 = any(&v129);
					if v130 {
						id9db68f59a71ab43(cx, fp.wrapping_add(56832), v107, v124, v120);
						v134 = fla((fp as u64).wrapping_add(59904), 64);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v107, 64);
						break 'b9;
					} else {
						i22d96c7c8f2830dc(cx, fp.wrapping_add(56832), v107, v126, v120);
						v138 = fla((fp as u64).wrapping_add(59904), 64);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v107, 64);
						break 'b9;
					}
				}
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v107, 64);
				v142 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v61.0[r], v107.0[r])));
				v143 = i936ffcc34030fcc5(cx, fp.wrapping_add(56832), v107, v44, v142);
				v144 = fla((fp as u64).wrapping_add(38144), 104);
				v146 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v61.0[r], v107.0[r])));
				v147 = i936ffcc34030fcc5(cx, fp.wrapping_add(56832), v107, v44, v146);
				v148 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v107, 64);
				v150 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v152 = lda_u32_o(add64(v150, splat64(4u64 as u64)), v107);
				v153 = fla((fp as u64).wrapping_add(41472), 4);
				i144163cf7ba8b1da(cx, fp.wrapping_add(56832), v107, v147, v111, v152);
				v155 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v107, 104);
				v158 = fla((fp as u64).wrapping_add(44800), 360);
				i0d3f2633aadbbd6c(cx, fp.wrapping_add(56832), v107, v111, v121, v143, v144);
				v160 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v107, 360);
				i4b4fe52bde2c52e0(cx, fp.wrapping_add(56832), v107, v158, v143, v96);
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

/// `cache_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5a21bc2a2b96d634(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = i06ccfcdda3f6aa2a(cx, fp.wrapping_add(0), v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wv_counts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5a47d9cbee868f34(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = ic705dfdcf67fdde9(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v18);
			v30 = i15af50fa3127a620(cx, fp.wrapping_add(2048), v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v53 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v44);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `ord_a1`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5a7508343b0758c2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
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
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 2])));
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
			v19 = ic732a8dda22599ab(cx, fp.wrapping_add(0), v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5a780c32996cb85b(cx: Cx) {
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
	i88c2e05ed1d55ff9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5a8dd9637af2a82e(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v7: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v59: R<2>;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v128: u32;
	let mut v111: u64;
	let mut v116: u32;
	let mut v120: u32;
	v7 = k;
	v20 = (((a0 as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = cne_r(a3, splat(0u32 as u32));
	v29 = and_r(v7, v28);
	v30 = bic_r(v7, v29);
	v31 = any(&v30);
	if v31 {
		if v31 {
			if ((0u32 < v20)) {
				v35 = 0u32;
				'l7: loop {
					'b10: {
						v42 = a1.wrapping_add((((v35.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v43 = v42.wrapping_add(360u64);
						v44 = (((v43 as u64)) as *const u32).read_unaligned();
						v45 = (v44 != 0u32);
						if v45 {
							v59 = splat(if v45 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v55 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v57 = bsl_r(v30, splat(if ((v55 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v59 = v57;
							break 'b10;
						}
					}
					'b15: {
						v60 = v59;
						v61 = and_r(v30, v60);
						v62 = a2.wrapping_add(0u64);
						v63 = (((base_on(&v61, (v62 as u64)) as u64)) as *const u32).read_unaligned();
						v66 = and_r(v59, splat(if ((v63 == 0u32)) { u32::MAX } else { 0 }));
						v67 = and_r(v30, v66);
						v68 = any(&v67);
						if v68 {
							'b16: {
								v70 = a2.wrapping_add(4u64);
								v71 = v22.wrapping_shl(2u32 as u32);
								v72 = (((v43 as u64)) as *const u32).read_unaligned();
								if ((v72 != 0u32)) {
									v79 = 1u32;
									break 'b16;
								} else {
									v79 = 0u32;
									break 'b16;
								}
							}
							'b24: {
								v80 = (v71 | v79);
								v82 = (((v42.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v82 != 0u32)) {
									v87 = 2u32;
									break 'b24;
								} else {
									v87 = 0u32;
									break 'b24;
								}
							}
							(((v70 as u64)) as *mut u32).write_unaligned(((v80 | v87)));
							(((v62 as u64)) as *mut u32).write_unaligned(1u32);
							break 'b15;
						} else {
							break 'b15;
						}
					}
					'b23: {
						if v31 {
							if ((0u32 < v24)) {
								v92 = 0u32;
								'l25: loop {
									'b32: {
										v99 = (((a2.wrapping_add((((v26.wrapping_add(v35.wrapping_mul(v24)).wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v99 != 4294967295u32)) {
											v111 = a2.wrapping_add((((72u32.wrapping_add(v99) as u64)).wrapping_mul(4u64)));
											v116 = (((v42.wrapping_add((((60u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v111 as u64)) as *mut u32).write_unaligned(v116);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v31 {
										v120 = v92.wrapping_add(1u32);
										if v31 {
											if ((v120 < v24)) {
												v92 = v120;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v31 {
						v128 = v35.wrapping_add(1u32);
						if v31 {
							if ((v128 < v20)) {
								v35 = v128;
								continue 'l7;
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5aaa497098422b93(cx: Cx) {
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
	i250c24fc0c70c906(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `semi_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5b128cf37a47f840(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: bool, a3: R<2>, a4: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<4>;
	let mut v6: R<2>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v88: R<2>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v127: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<4>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	'b5: {
		v0 = k;
		v175 = fla((fp as u64).wrapping_add(0), 4);
		v176 = (fp as u64).wrapping_add(0);
		v177 = a4.wrapping_sub(v176);
		v178 = add64(v175, splat64(v177 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v19 = (fp as u64).wrapping_add(6656);
		v20 = (fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (fp as u64).wrapping_add(6912);
		core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (fp as u64).wrapping_add(7424);
		core::ptr::copy((v20 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i5080c59c9b0d9dc6(cx, fp.wrapping_add(9728), v0, a0, splat(v53 as u32), a3);
		v55 = (fp as u64).wrapping_add(6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i5080c59c9b0d9dc6(cx, fp.wrapping_add(9728), v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 2])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				{ let v = splat(v64 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = i307faa14147afc14(cx, fp.wrapping_add(16896), v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 2]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						{ let v = splat(v102 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v96, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (fp as u64).wrapping_add(7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = i307faa14147afc14(cx, fp.wrapping_add(16896), v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					{ let v = splat(v144 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = i307faa14147afc14(cx, fp.wrapping_add(16896), v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (fp as u64).wrapping_add(7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = i307faa14147afc14(cx, fp.wrapping_add(16896), v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5b2b9be2d0159a11(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = if109092ab923e012(cx, fp.wrapping_add(3072), v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `sk_estimate`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5b38b2f220c5c2f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v8: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v69: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v75: R<4>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i8c2c37a9e2258d93(cx, fp.wrapping_add(2048), v36, cat_w(a1, R([vdupq_n_u32(0); 2])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5b621ff1eb59974b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5b8380d912c86c28(cx: Cx) {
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
	ia1e0a66626026260(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_view_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5b99a8197d686f2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v63: R<2>;
	let mut v70: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v29: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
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

/// `intern_place`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5ba6c01da8578642(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i5257dedfb0a7e219(cx, fp.wrapping_add(3072), v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `probe_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5bd277a9795e85a0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v103: R<4>;
	v3 = k;
	v17 = 0u64;
	v18 = 0u32;
	v19 = false;
	(v21, v22, v23, v24, v25, v26, v27, v28) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v29 = any(&v21);
		if v29 {
			v32 = cne_r(v22, splat(4294967295u32 as u32));
			v33 = and_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v37 = fla((fp as u64).wrapping_add(6912), 80);
					v38 = fla((fp as u64).wrapping_add(9472), 80);
					v39 = (l64(a0)[first(&v33) & 7] as u64);
					v41 = eq64(a0, splat64(v39 as u64));
					v42 = bic_r(v33, v41);
					v43 = any(&v42);
					if v43 {
						i104bff03d31c4beb(cx, fp.wrapping_add(13312), v33, a0, v22);
						v47 = fla((fp as u64).wrapping_add(22016), 80);
						cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v33, 80);
						break 'b8;
					} else {
						ibac819690b708a79(cx, fp.wrapping_add(13312), v33, v39, v22);
						v51 = fla((fp as u64).wrapping_add(22016), 80);
						cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v33, 80);
						break 'b8;
					}
				}
				'b11: {
					cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v33, 80);
					v56 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v58 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v60 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v62 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v64 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v65 = bsl_w(v33, v56, v23);
					v66 = bsl_r(v33, v58, v24);
					v67 = bsl_r(v33, v60, v25);
					v68 = bsl_r(v33, v62, v26);
					v69 = bsl_r(v33, v64, v27);
					v71 = (((a2 as u32)) & 15u32);
					v72 = v69;
					v73 = and_r(v33, v72);
					v74 = bic_r(v33, v72);
					v75 = (a3 > 0u32);
					if v75 {
						v81 = lda_u64(add64(v65, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v71)) as u64)) as u64)), v73);
						v83 = bsl_r(v73, ne64(v81, splat64(0u64 as u64)), splat(if v75 { u32::MAX } else { 0 }));
						v86 = v83;
						break 'b11;
					} else {
						v86 = splat(if v75 { u32::MAX } else { 0 });
						break 'b11;
					}
				}
				'b14: {
					v87 = and_r(v86, splat(1));
					v88 = any(&v74);
					if v88 {
						v90 = i93eae3c0eb9d9b26(cx, fp.wrapping_add(13312), v74, v37, splat64(a2 as u64), splat(a3 as u32));
						v92 = bsl_r(v74, and_r(v90, splat(1)), v87);
						v95 = v92;
						break 'b14;
					} else {
						v95 = v87;
						break 'b14;
					}
				}
				v97 = cne_r(v95, R([vdupq_n_u32(0); 2]));
				v98 = bic_r(v33, v97);
				v103 = bsl_w(v33, add64(v28, bsl_w(v98, cat_w(sub_r(v67, v66), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v28);
				(v21, v22, v23, v24, v25, v26, v27, v28) = (v33, v68, v65, v66, v67, v68, v69, v103);
				continue 'l1;
			} else {
				return v28;
			}
		} else {
			return v28;
		}
	}
}

/// `po_group_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5c18a4b842b78c41(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v28: R<4>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v49: R<4>;
	let mut v246: u64;
	let mut v51: R<4>;
	let mut v247: u64;
	let mut v53: R<4>;
	let mut v248: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v244: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v199: R<4>;
	let mut v249: u64;
	let mut v201: R<4>;
	let mut v251: u64;
	let mut v203: R<4>;
	let mut v250: u64;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i16b080619e39f1cf(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v17 = i644988230274233f(cx, fp.wrapping_add(14848), v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((fp as u64).wrapping_add(11264), 4);
								v246 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(11520), 4);
								v247 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(11776), 4);
								v248 = (fp as u64).wrapping_add(11776);
								{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v45, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = ib98a51ff768c4b69(cx, fp.wrapping_add(14848), v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = i644988230274233f(cx, fp.wrapping_add(14848), v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = iadb5b535ca76e927(cx, fp.wrapping_add(14848), v82, a0, a1, splat(v31 as u32), v246, v247);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = i75f1b8b47e084adc(cx, fp.wrapping_add(14848), v94, a0, a1, splat(v31 as u32), v25, v248);
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((fp as u64).wrapping_add(12544), 8);
															stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12544)).wrapping_add(j as u64 * 8)) as *mut u8);
															v138 = ic3863ad712add64a(cx, fp.wrapping_add(14848), v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v146 = i5998d654bf145ba9(cx, fp.wrapping_add(14848), v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 2])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v157 = i9693d66bacec324c(cx, fp.wrapping_add(14848), v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 2])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = i75f1b8b47e084adc(cx, fp.wrapping_add(14848), v185, a0, a1, splat(v31 as u32), a3, v248);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(12800), 4);
														v249 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(13056), 4);
														v251 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(13312), 4);
														v250 = (fp as u64).wrapping_add(13312);
														{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v195, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
														v205 = i16b080619e39f1cf(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32));
														v206 = i4c90cef3ae5853dc(cx, fp.wrapping_add(14848), v195, v205, v189, v249);
														v207 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
														v208 = if2493b2dc9286473(cx, fp.wrapping_add(14848), v195, a0, v179, v206, v207, v250);
														v209 = i5bd277a9795e85a0(cx, fp.wrapping_add(14848), v195, a0, v179, 0u64, 0u32);
														v210 = if438cc0cf09d1372(cx, fp.wrapping_add(14848), v195, a0, a1, splat(v31 as u32), v179, v189, v209, v251);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = ic5d104877e342f2e(cx, fp.wrapping_add(14848), v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `wv_run_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5c38e55be604cd09(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v21: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: u32;
	v1 = k;
	v12 = add64(a0, splat64(176u64 as u64));
	v13 = lda_u64(v12, v1);
	v14 = i5424fdea413933e1(cx, fp.wrapping_add(11264), v1, v13, a2);
	(v16, v17, v18) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v23 = lda_u64(v12, v16);
				v27 = lda_u32(add64(v23, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v16);
				v30 = and_r(clt_r(splat(v17 as u32), v27), v18);
				v31 = and_r(v16, v30);
				v32 = any(&v31);
				if v32 {
					'b9: {
						v38 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((v17 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v39 = and_r(v31, v38);
						v40 = any(&v39);
						if v40 {
							v43 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v39, a3, a4, splat(v17 as u32));
							v48 = i14c48741e62d6031(cx, fp.wrapping_add(11264), v39, a0, a1, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v17))) as u32)));
							v50 = bsl_r(v39, eq64(v43, v48), v18);
							v53 = v50;
							break 'b9;
						} else {
							v53 = v18;
							break 'b9;
						}
					}
					if v32 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v31, v55, v53);
						continue 'l1;
					} else {
						v21 = v53;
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

/// `merge_places_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5c6334d70e97b409(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		iad9e486a0ca9127d(cx, fp.wrapping_add(62464), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(62464), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(62464), v2, v26, v22);
		v29 = (fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = if4d177b29973b08b(cx, fp.wrapping_add(62464), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(62464);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (fp as u64).wrapping_add(25600);
				ibe55576298da7a80(cx, fp.wrapping_add(62464), v2, v13);
				v48 = (fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (fp as u64).wrapping_add(32512);
				ibe55576298da7a80(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (fp as u64).wrapping_add(39424);
				ibe55576298da7a80(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (fp as u64).wrapping_add(46336);
				i4c3f62cd1f076c70(cx, fp.wrapping_add(62464), v2, v13, v33);
				v75 = (fp as u64).wrapping_add(99840);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 480);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(62464), v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5c696677703b3c6b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		iad9e486a0ca9127d(cx, fp.wrapping_add(39936), v3, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(39936), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v3, a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25600);
				ibe55576298da7a80(cx, fp.wrapping_add(39936), v3, v12);
				v56 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(32512);
				ibe55576298da7a80(cx, fp.wrapping_add(39936), v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5cbd18879317efb2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i4a2f800bba0423f2(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = i9cf8d582d511bb00(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i01f52b41d832f55b(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i7388801f1dfd75a1(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5ce141f3b63f194c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = ia7ecbba02fba3551(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i113d0707e7209926(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5d73826515be0522(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i2b0e86c58884f0fd(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i13b77bae45dcdda5(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = iafc29c6daea6dbad(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = ia930ad5c37c8879a(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `enc_join`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5dbf4b3b76f0f47a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) {
	let mut v4: R<2>;
	let mut v272: R<4>;
	let mut v273: u64;
	let mut v274: u64;
	let mut v275: R<4>;
	let mut v35: R<4>;
	let mut v36: i64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: R<4>;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v279: u64;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v280: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v133: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v183: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v186: u32;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	v4 = k;
	v272 = fla((fp as u64).wrapping_add(0), 4);
	v273 = (fp as u64).wrapping_add(0);
	v274 = a1.wrapping_sub(v273);
	v275 = add64(v272, splat64(v274 as u64));
	v35 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v4);
	v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v37 = fla((fp as u64).wrapping_add(13056), 88);
	v38 = add64(v37, splat64(40u64 as u64));
	v39 = (!0u64);
	v40 = (fp as u64).wrapping_add(22016);
	v41 = v40.wrapping_add(0u64);
	(((v41 as u64)) as *mut u64).write_unaligned(v39);
	v43 = v40.wrapping_add(8u64);
	(((v43 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v45 = (fp as u64).wrapping_add(15872);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v48 = add64(v37, splat64(56u64 as u64));
	(((v41 as u64)) as *mut u64).write_unaligned(0u64);
	(((v43 as u64)) as *mut i64).write_unaligned(v36);
	v51 = (fp as u64).wrapping_add(16384);
	cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v40 as u64); 8], &v4, 16);
	v54 = add64(v275, splat64(640u64 as u64));
	v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	(v57, v58, v59, v60, v61, v62, v63, v64) = (v4, 0u32, splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v36 as u64), splat64(v36 as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v65 = any(&v57);
			if v65 {
				v79 = v58.wrapping_mul(128u32);
				v80 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
				v82 = clt_r(splat(v79 as u32), v80);
				v83 = and_r(v57, v82);
				v84 = any(&v83);
				if v84 {
					v88 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v90 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v92 = add_r(v88, mul_r(splat(v58 as u32), v90));
					v93 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v94 = sub_r(v93, splat(v79 as u32));
					v96 = clt_r(splat(128u32 as u32), v94);
					v97 = bic_r(v83, v96);
					v98 = bsl_r(v97, v94, splat(128u32 as u32));
					v101 = lda_u64(add64(v35, cat_w(v92, R([vdupq_n_u32(0); 2]))), v83);
					v105 = lda_u64(add64(v35, cat_w(add_r(v92, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					v106 = fla((fp as u64).wrapping_add(18432), 4);
					v279 = (fp as u64).wrapping_add(18432);
					v110 = lda_u64(add64(v35, cat_w(add_r(v92, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v110; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18432)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v112 = fla((fp as u64).wrapping_add(18688), 4);
					v116 = lda_u64(add64(v35, cat_w(add_r(v92, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v116; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18688)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v118 = fla((fp as u64).wrapping_add(18944), 4);
					v280 = (fp as u64).wrapping_add(18944);
					v122 = lda_u64(add64(v35, cat_w(add_r(v92, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v122; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v124 = fla((fp as u64).wrapping_add(19200), 4);
					v128 = lda_u64(add64(v35, cat_w(add_r(v92, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					{ let v: R<4> = v128; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v83, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(19200)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v133 = lda_u32(add64(v35, cat_w(add_r(v92, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v83);
					sta_u64(add64(v35, cat_w(add_r(v92, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v59);
					sta_u32(add64(v35, cat_w(add_r(v92, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v83, v60);
					v143 = lt64s(v101, v61);
					v144 = bic_r(v83, v143);
					v146 = bsl_w(v83, bsl_w(v144, v61, v101), v61);
					v148 = lt64s(v62, v105);
					v149 = bic_r(v83, v148);
					v151 = bsl_w(v83, bsl_w(v149, v62, v105), v62);
					v153 = lt64s(v63, v101);
					v154 = bic_r(v83, v153);
					v156 = bsl_w(v83, bsl_w(v154, v63, v101), v63);
					v157 = fla((fp as u64).wrapping_add(19712), 4);
					i13eb22af6cb7a01a(cx, fp.wrapping_add(21504), v83, v38, v279);
					v159 = fla((fp as u64).wrapping_add(23040), 16);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v162 = fla((fp as u64).wrapping_add(20224), 4);
					iffc2803018e82bd8(cx, fp.wrapping_add(21504), v83, v48, v280);
					cpy(at((fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((fp as u64).wrapping_add(23040), iota(0), 16), &v83, 16);
					v168 = bsl_r(v83, add_r(v60, and_r(v133, splat(65535u32 as u32))), v60);
					v169 = cat_w(v98, R([vdupq_n_u32(0); 2]));
					v170 = v105;
					v172 = sub64(v170, v101);
					v173 = { let w0 = l64(v172); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v179 = bsl_w(v83, add64(v59, mul64(v169, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v173))), R([vdupq_n_u32(0); 2])))), v59);
					v183 = bsl_r(v83, orr_r(v64, cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v64);
					if v84 {
						v186 = v58.wrapping_add(1u32);
						(v57, v58, v59, v60, v61, v62, v63, v64) = (v83, v186, v179, v168, v146, v151, v156, v183);
						continue 'l1;
					} else {
						(v67, v68, v69, v70, v71, v72) = (v146, v151, v179, v168, v156, v183);
						break 'b6;
					}
				} else {
					(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
					break 'b6;
				}
			} else {
				(v67, v68, v69, v70, v71, v72) = (v61, v62, v59, v60, v63, v64);
				break 'b6;
			}
		}
		'b11: {
			v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v75 = ceq_r(v73, splat(0u32 as u32));
			v76 = bic_r(v4, v75);
			v77 = any(&v76);
			if v77 {
				v189 = i29710ab15205287a(cx, fp.wrapping_add(21504), v76, a0, a1, splat(0u32 as u32));
				v190 = bsl_w(v76, v189, splat64((0i64 as i64) as u64));
				v193 = v190;
				break 'b11;
			} else {
				v193 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v194 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v196 = ceq_r(v194, splat(0u32 as u32));
			v197 = bic_r(v4, v196);
			v198 = any(&v197);
			if v198 {
				v200 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
				v202 = i29710ab15205287a(cx, fp.wrapping_add(21504), v197, a0, a1, sub_r(v200, splat(1u32 as u32)));
				v203 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v274 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
				v204 = i18623427d6a3a8a9(cx, fp.wrapping_add(21504), v197, v193, v202, v203);
				v205 = bsl_w(v197, v204, splat64((0i64 as i64) as u64));
				v208 = v205;
				break 'b14;
			} else {
				v208 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v35, cat_w(a2, R([vdupq_n_u32(0); 2]))), v4, v67);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v68);
		v218 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v219 = fla((fp as u64).wrapping_add(13096), 88);
		v220 = ld_u64(((fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64_o(v218, v4, v220);
		v224 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v225 = fla((fp as u64).wrapping_add(13104), 88);
		v226 = ld_u64(((fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64_o(v224, v4, v226);
		v230 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v231 = fla((fp as u64).wrapping_add(13112), 88);
		v232 = ld_u64(((fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64_o(v230, v4, v232);
		v236 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v237 = fla((fp as u64).wrapping_add(13120), 88);
		v238 = ld_u64(((fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64_o(v236, v4, v238);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v69);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v70);
		sta_u32_o(add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v55);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v71);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v193);
		sta_u64_o(add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v208);
		v266 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v267 = v72;
		v268 = bic_r(v4, v267);
		sta_u32_o(v266, v4, bsl_r(v268, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

