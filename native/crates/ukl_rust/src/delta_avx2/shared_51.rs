//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaca28620404a1f8c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v96: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v91: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v103: u64;
	let mut v109: i32;
	let mut v110: bool;
	let mut v111: bool;
	let mut v83: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v178: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v141: i64;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v167: u32;
	let mut v213: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v159: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v235: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v270: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v262: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b23;
									} else {
										v78 = v42;
										break 'b23;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b15: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				'b22: {
					if v31 {
						if ((0u32 < a3)) {
							(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
							'l24: loop {
								'b36: {
									v103 = (((base_on(&v98, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v109 = (((base_on(&v98, (a2.wrapping_add(((v103.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v110 = (v109 > (0i64 as i32));
									v111 = any(&v98);
									if v111 {
										(v123, v124, v125) = (v98, splat(if v110 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v126 = v124;
												v127 = and_r(v123, v126);
												v128 = any(&v127);
												if v128 {
													v141 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v127, a2, v99, v125);
													v143 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v144 = 8u32.wrapping_mul(v125);
													v145 = add_r(v143, splat(v144 as u32));
													v148 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v127, v145), 1);
													v151 = bsl_r(v127, eq64(splat64(v141 as u64), v148), v124);
													v154 = v151;
													break 'b46;
												} else {
													v154 = v124;
													break 'b46;
												}
											}
											v155 = bsl_r(v123, v154, v124);
											v156 = bic_r(v123, v100);
											v157 = any(&v156);
											if v157 {
												v159 = v125.wrapping_add(1u32);
												if v157 {
													if ((v159 < 4u32)) {
														(v123, v124, v125) = (v156, v155, v159);
														continue 'l35;
													} else {
														v130 = v155;
														break 'b36;
													}
												} else {
													v130 = v155;
													break 'b36;
												}
											} else {
												v130 = v155;
												break 'b36;
											}
										}
									} else {
										v130 = splat(if v110 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v131 = bic_r(v98, v100);
								v132 = v130;
								v133 = and_r(v131, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v101);
								v135 = orr_r(v100, v133);
								v136 = bic_r(v98, v135);
								v137 = any(&v136);
								if v137 {
									v167 = v99.wrapping_add(1u32);
									if v137 {
										if ((v167 < a3)) {
											(v98, v99, v100, v101) = (v136, v167, v135, v134);
											continue 'l24;
										} else {
											(v113, v114) = (v135, v134);
											break 'b22;
										}
									} else {
										(v113, v114) = (v135, v134);
										break 'b22;
									}
								} else {
									(v113, v114) = (v135, v134);
									break 'b22;
								}
							}
						} else {
							(v113, v114) = (v28, v29);
							break 'b22;
						}
					} else {
						(v113, v114) = (v28, v29);
						break 'b22;
					}
				}
				v115 = bic_r(v30, v113);
				v116 = any(&v115);
				if v116 {
					if ((a4 == 4294967295u32)) {
						v178 = bsl_r(v115, splat(if true { u32::MAX } else { 0 }), v114);
						v96 = v178;
						break 'b15;
					} else {
						if v116 {
							v181 = fla((cx.fp as u64).wrapping_add(6912), 368);
							v183 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v184 = add_r(v183, splat(0u32 as u32));
							v187 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v184), 1);
							v188 = v187;
							v189 = fla((cx.fp as u64).wrapping_add(38144), 368);
							v190 = fla((cx.fp as u64).wrapping_add(49920), 368);
							i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(73728), ..cx }, v115, a0, splat(a4 as u32));
							v192 = fla((cx.fp as u64).wrapping_add(91648), 368);
							cpyb((cx.fp as u64).wrapping_add(49920), (cx.fp as u64).wrapping_add(91648), &v115, 368);
							cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(49920), &v115, 368);
							v195 = fla((cx.fp as u64).wrapping_add(38448), 368);
							{ let i = words1(iota(0)); stj_u32(v115, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(38448)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v197 = fla((cx.fp as u64).wrapping_add(38424), 368);
							{ let i = words1(iota(0)); stj_u64(v115, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(38424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v199 = fla((cx.fp as u64).wrapping_add(38408), 368);
							{ let i = words1(iota(0)); stj_u64(v115, v188, |j| (((cx.fp as u64).wrapping_add(38408)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
							v201 = fla((cx.fp as u64).wrapping_add(61952), 368);
							cpyb((cx.fp as u64).wrapping_add(61952), (cx.fp as u64).wrapping_add(38144), &v115, 368);
							v203 = fla((cx.fp as u64).wrapping_add(18688), 368);
							cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(61952), &v115, 368);
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v115, 368);
							v206 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v115, v181);
							(v209, v210, v211, v212) = (v115, v206, v113, v114);
							'l45: loop {
								'b57: {
									v213 = any(&v209);
									if v213 {
										v221 = cne_r(v210, splat(4294967295u32 as u32));
										v222 = and_r(v209, v221);
										v223 = any(&v222);
										if v223 {
											'b65: {
												if v223 {
													(v228, v229, v230) = (v222, splat(if true { u32::MAX } else { 0 }), 1u32);
													'l64: loop {
														'b70: {
															v231 = v229;
															v232 = and_r(v228, v231);
															v233 = any(&v232);
															if v233 {
																v246 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, a0, a4, v210, v230);
																v247 = 8u32.wrapping_mul(v230);
																v248 = add_r(v183, splat(v247 as u32));
																v251 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v232, v248), 1);
																v254 = bsl_r(v232, eq64(v246, v251), v229);
																v257 = v254;
																break 'b70;
															} else {
																v257 = v229;
																break 'b70;
															}
														}
														v258 = bsl_r(v228, v257, v229);
														v259 = bic_r(v228, v211);
														v260 = any(&v259);
														if v260 {
															v262 = v230.wrapping_add(1u32);
															if v260 {
																if ((v262 < 4u32)) {
																	(v228, v229, v230) = (v259, v258, v262);
																	continue 'l64;
																} else {
																	v235 = v258;
																	break 'b65;
																}
															} else {
																v235 = v258;
																break 'b65;
															}
														} else {
															v235 = v258;
															break 'b65;
														}
													}
												} else {
													v235 = splat(if true { u32::MAX } else { 0 });
													break 'b65;
												}
											}
											v236 = bic_r(v222, v211);
											v237 = v235;
											v238 = and_r(v236, v237);
											v239 = bsl_r(v238, splat(if false { u32::MAX } else { 0 }), v212);
											v240 = orr_r(v211, v238);
											v241 = bic_r(v222, v240);
											v242 = any(&v241);
											if v242 {
												v270 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v241, v181);
												(v209, v210, v211, v212) = (v241, v270, v240, v239);
												continue 'l45;
											} else {
												(v215, v216) = (v240, v239);
												break 'b57;
											}
										} else {
											(v215, v216) = (v211, v212);
											break 'b57;
										}
									} else {
										(v215, v216) = (v211, v212);
										break 'b57;
									}
								}
								v217 = bic_r(v115, v215);
								v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v216);
								v96 = v218;
								break 'b15;
							}
						} else {
							v96 = v114;
							break 'b15;
						}
					}
				} else {
					v96 = v114;
					break 'b15;
				}
			} else {
				v96 = v29;
				break 'b15;
			}
		}
		return v96;
	}
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iace98664959b89a6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v150: u64;
	let mut v151: u32;
	let mut v158: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v166: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v197: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v192: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v200: R<1>;
	let mut v205: u64;
	let mut v206: bool;
	let mut v224: u32;
	let mut v225: u64;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: u32;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v7, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v7, v102);
		v104 = bic_r(v7, v103);
		v105 = any(&v104);
		if v105 {
			v117 = cne_r(v85, splat(0u32 as u32));
			v118 = and_r(v104, v117);
			v119 = orr_r(v103, v118);
			v120 = bic_r(v104, v119);
			v121 = any(&v120);
			if v121 {
				v125 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v126 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v125);
				v128 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v128);
				v130 = (((v74 as u64)) as *const u32).read_unaligned();
				(v133, v134, v135, v136) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v137 = any(&v133);
						if v137 {
							v143 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v145 = splat(if ((v134 < v143)) { u32::MAX } else { 0 });
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								'b22: {
									v150 = v126.wrapping_add(324u64);
									v151 = (((v150 as u64)) as *const u32).read_unaligned();
									v158 = (((v126.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v151.wrapping_mul(v134).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v161 = splat(if ((v158.wrapping_shr(28u32 as u32) == 6u32)) { u32::MAX } else { 0 });
									v162 = and_r(v146, v161);
									v163 = any(&v162);
									if v163 {
										v166 = (((v150 as u64)) as *const u32).read_unaligned();
										v173 = (((v126.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_mul(v134).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v174 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v162, v129, v173, v130);
										v178 = (((v129.wrapping_add(((v174.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v180 = bsl_r(v162, add_r(v135, splat(1u32 as u32)), v135);
										v182 = cgt_r(splat(v178 as u32), v136);
										v183 = and_r(v162, v182);
										v184 = bsl_r(v183, splat(v178 as u32), v136);
										(v187, v188) = (v180, v184);
										break 'b22;
									} else {
										(v187, v188) = (v135, v136);
										break 'b22;
									}
								}
								v189 = bic_r(v146, v119);
								v190 = any(&v189);
								if v190 {
									v192 = v134.wrapping_add(1u32);
									(v133, v134, v135, v136) = (v189, v192, v187, v188);
									continue 'l13;
								} else {
									(v139, v140) = (v187, v188);
									break 'b18;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b18;
							}
						} else {
							(v139, v140) = (v135, v136);
							break 'b18;
						}
					}
					(v195, v196) = (v120, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v197 = any(&v195);
							if v197 {
								v211 = clt_r(v196, mul_r(splat(2u32 as u32), v139));
								v212 = and_r(v195, v211);
								v213 = any(&v212);
								if v213 {
									v217 = bsl_r(v212, mul_r(v196, splat(2u32 as u32)), v196);
									v218 = bic_r(v212, v119);
									(v195, v196) = (v218, v217);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v200 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v196));
						v205 = (l64(cat_w(add_r(v200, mul_r(mul_r(splat(8u32 as u32), v140), v196)), R([vdupq_n_u32(0); 1])))[first(&v120) & 7] as u64);
						v206 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v82, 4u32, v205);
						if ((!v206)) {
							return ;
						} else {
							if v121 {
								v224 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v225 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v224);
								(((v225.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v196)[last(&v120)] as u32));
								(((v225.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v140)[last(&v120)] as u32));
								(v232, v233) = (v120, 0u32);
								'l34: loop {
									v234 = any(&v232);
									if v234 {
										v238 = clt_r(splat(v233 as u32), mul_r(splat(4u32 as u32), v196));
										v239 = and_r(v232, v238);
										v240 = any(&v239);
										if v240 {
											(((v225.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											v248 = bic_r(v239, v119);
											v249 = any(&v248);
											if v249 {
												v252 = v233.wrapping_add(1u32);
												(v232, v233) = (v248, v252);
												continue 'l34;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad0e34ac31a6cb4c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = id019b37391c994cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a2, splat64(324u64 as u64)), v18);
			v29 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v18);
			v30 = i0f7e21ef9d62801b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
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
			v53 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v44);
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

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad16fd400158a96b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = id15618642c4c58b0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad592f662d3d486f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<1>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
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
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words1(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad66ce22bd29d3f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i87e4e4d086b440cf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = i2698fa31e6fb6370(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iada155d3822f1a93(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v35: R<1>;
	let mut v39: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v42: R<1>;
	'b3: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v18 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v3);
		v20 = ceq_r(v18, splat(17u32 as u32));
		v21 = and_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i3a2cb76820321a4c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v21, a0, a1, a2, a3);
			(v27, v28) = (v21, v24);
			break 'b3;
		} else {
			(v27, v28) = (v12, splat(v13 as u32));
			break 'b3;
		}
	}
	'b7: {
		v29 = bic_r(v3, v27);
		v30 = any(&v29);
		if v30 {
			v32 = i9c24c56b0853f7bb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v29, a0, a1, a2, a3);
			(v37, v38) = (v29, v32);
			'l6: loop {
				'b12: {
					v39 = any(&v37);
					if v39 {
						v47 = ne64(and_r(v38, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v48 = and_r(v37, v47);
						v49 = any(&v48);
						if v49 {
							v53 = i9c24c56b0853f7bb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v48, a0, a1, a2, (lo::<1, 2>(v38)));
							v54 = bsl_w(v48, v53, v38);
							(v37, v38) = (v48, v54);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_r(v29, (lo::<1, 2>(v38)), v28);
				v35 = v42;
				break 'b7;
			}
		} else {
			v35 = v28;
			break 'b7;
		}
	}
	return v35;
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae450c0def09161b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae8da36e92235252(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v59: R<1>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<1>;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v147: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v176: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v199: u32;
	let mut v202: u32;
	let mut v206: u32;
	let mut v210: u32;
	let mut v211: bool;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v262: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v322: R<1>;
	let mut v323: u32;
	let mut v227: u32;
	let mut v231: u32;
	let mut v232: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v277: bool;
	let mut v324: bool;
	let mut v250: bool;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: u32;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v281: u64;
	let mut v282: u32;
	let mut v287: u32;
	let mut v291: u32;
	let mut v292: u32;
	let mut v297: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v255: R<1>;
	let mut v257: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v333: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v344: u32;
	let mut v346: bool;
	let mut v374: bool;
	let mut v311: u32;
	let mut v349: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v385: u32;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v319: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v416: bool;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v369: u32;
	let mut v406: u32;
	let mut v431: u32;
	let mut v434: u32;
	let mut v438: u32;
	let mut v442: u32;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v451: bool;
	let mut v462: R<1>;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: u32;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v469: bool;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v615: bool;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v590: u32;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v482: u32;
	let mut v486: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v500: u32;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v506: u32;
	let mut v632: u32;
	let mut v635: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v651: R<1>;
	let mut v652: i64;
	let mut v653: i32;
	let mut v654: i64;
	let mut v655: u32;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: bool;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v679: bool;
	let mut v693: R<1>;
	let mut v694: u32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v1014: u64;
	let mut v1015: u32;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v587: u32;
	let mut v527: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v703: bool;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v1023: u64;
	let mut v535: bool;
	let mut v538: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v969: u32;
	let mut v548: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v560: u32;
	let mut v561: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v567: R<1>;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v711: u32;
	let mut v716: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v725: u32;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v739: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v745: u32;
	let mut v573: u64;
	let mut v577: u32;
	let mut v580: bool;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v585: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v771: R<1>;
	let mut v772: u32;
	let mut v773: R<1>;
	let mut v966: u32;
	let mut v774: bool;
	let mut v802: bool;
	let mut v776: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v777: R<1>;
	let mut v782: R<1>;
	let mut v783: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v788: R<1>;
	let mut v791: u64;
	let mut v792: u32;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: u32;
	let mut v797: R<1>;
	let mut v798: u32;
	let mut v800: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v838: R<1>;
	let mut v840: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v814: bool;
	let mut v929: R<1>;
	let mut v930: u32;
	let mut v931: R<1>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v861: bool;
	let mut v822: u32;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v932: bool;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u32;
	let mut v873: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v879: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v934: R<1>;
	let mut v885: u64;
	let mut v889: u32;
	let mut v892: bool;
	let mut v893: R<1>;
	let mut v896: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v834: u32;
	let mut v942: R<1>;
	let mut v945: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v897: R<1>;
	let mut v900: R<1>;
	let mut v902: R<1>;
	let mut v908: R<1>;
	let mut v955: u32;
	let mut v958: R<1>;
	let mut v960: R<2>;
	let mut v961: R<1>;
	let mut v909: bool;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 1]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v124 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v119, splat(v124 as u32));
			v126 = v125;
			v127 = bic_r(v28, v126);
			v128 = any(&v127);
			if v128 {
				'b8: {
					v131 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v132 = (v131 != 0u32);
					if v132 {
						v147 = splat(if v132 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v143 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v145 = bsl_r(v127, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v147 = v145;
						break 'b8;
					}
				}
				v148 = bsl_r(v127, v147, v125);
				v135 = v148;
				break 'b7;
			} else {
				v135 = v125;
				break 'b7;
			}
		}
		v136 = v135;
		v137 = and_r(v28, v136);
		v138 = bic_r(v28, v137);
		v139 = any(&v138);
		if v139 {
			v151 = cne_r(v119, splat(0u32 as u32));
			v152 = and_r(v138, v151);
			v153 = orr_r(v137, v152);
			v154 = bic_r(v138, v153);
			v155 = any(&v154);
			if v155 {
				v158 = (cx.fp as u64).wrapping_add(26880);
				iaed23c6a15af1a49(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v160 = (cx.fp as u64).wrapping_add(60928);
				core::ptr::copy((v160 as u64) as *const u8, (v158 as u64) as *mut u8, 216);
				v163 = (((v158.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v165 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v166 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v165);
				v167 = i85f50b0525f6e737(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v91, v108);
				v169 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v170 = v166.wrapping_add(504u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				(v174, v175) = (v154, 0u32);
				'l13: loop {
					'b18: {
						v176 = any(&v174);
						if v176 {
							v193 = splat(if ((v175 < v167)) { u32::MAX } else { 0 });
							v194 = and_r(v174, v193);
							v195 = any(&v194);
							if v195 {
								'b22: {
									v199 = 2784u32.wrapping_add(16u32.wrapping_mul(v175));
									v202 = (((v166.wrapping_add(((v199 as u64))) as u64)) as *const u32).read_unaligned();
									v206 = (((v166.wrapping_add(((v199.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v210 = (((v166.wrapping_add(((v199.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v211 = (v210 == 0u32);
									if v211 {
										v215 = bsl_r(v194, splat(if ((v206 > 0u32)) { u32::MAX } else { 0 }), splat(if v211 { u32::MAX } else { 0 }));
										v218 = v215;
										break 'b22;
									} else {
										v218 = splat(if v211 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								'b32: {
									v219 = v218;
									v220 = and_r(v194, v219);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v227 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
											v231 = (((v166.wrapping_add(((v227.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v232 = (v231 != 0u32);
											v233 = splat(if v232 { u32::MAX } else { 0 });
											v234 = and_r(v220, v233);
											v235 = any(&v234);
											if v235 {
												v250 = ifc8f061dfde82c12(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v234, v166, v227);
												v251 = bsl_r(v234, splat(if v250 { u32::MAX } else { 0 }), splat(if v232 { u32::MAX } else { 0 }));
												v254 = v251;
												break 'b37;
											} else {
												v254 = splat(if v232 { u32::MAX } else { 0 });
												break 'b37;
											}
										}
										v255 = bsl_r(v220, v254, splat(if false { u32::MAX } else { 0 }));
										v238 = v255;
										break 'b32;
									} else {
										v238 = splat(if false { u32::MAX } else { 0 });
										break 'b32;
									}
								}
								v241 = v166.wrapping_add(((v199.wrapping_add(8u32) as u64)));
								v242 = v238;
								v243 = bic_r(v194, v242);
								v245 = (words1(bsl_r(v243, splat(0u32 as u32), splat(1u32 as u32)))[first(&v194) & 7] as u32);
								(((v241 as u64)) as *mut u32).write_unaligned(v245);
								v247 = bic_r(v194, v153);
								v248 = any(&v247);
								if v248 {
									v257 = v175.wrapping_add(1u32);
									(v174, v175) = (v247, v257);
									continue 'l13;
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
					v178 = (cx.fp as u64).wrapping_add(37888);
					v179 = v166.wrapping_add(492u64);
					v180 = (((v179 as u64)) as *const u32).read_unaligned();
					v181 = v180.wrapping_add(7u32);
					v184 = ((v181 & ((!7u32)))).wrapping_add(0u32);
					v185 = (cx.fp as u64).wrapping_add(38656);
					i373632a0501b144b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167, v169, v184);
					v187 = (cx.fp as u64).wrapping_add(49152);
					core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 24);
					core::ptr::copy((v185 as u64) as *const u8, (v178 as u64) as *mut u8, 24);
					ib88206dfbdb0fcfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
					(v260, v261) = (v154, 0u32);
					'l21: loop {
						'b29: {
							v262 = any(&v260);
							if v262 {
								v265 = splat(if ((v261 < v167)) { u32::MAX } else { 0 });
								v266 = and_r(v260, v265);
								v267 = any(&v266);
								if v267 {
									'b40: {
										v271 = 2784u32.wrapping_add(16u32.wrapping_mul(v261));
										v274 = v166.wrapping_add(((v271.wrapping_add(8u32) as u64)));
										v275 = (((v274 as u64)) as *const u32).read_unaligned();
										v277 = (((v275 & 1u32)) != 0u32);
										if v277 {
											v281 = v166.wrapping_add(((v271 as u64)));
											v282 = (((v281 as u64)) as *const u32).read_unaligned();
											v287 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v282)) as u64))) as u64)) as *const u32).read_unaligned();
											v291 = (((v166.wrapping_add(((v287.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v292 = (((v281 as u64)) as *const u32).read_unaligned();
											v297 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v292)) as u64))) as u64)) as *const u32).read_unaligned();
											v301 = (((v166.wrapping_add(((v297.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v302 = icf6591b501459128(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v266, v178, v291, v301, true);
											v303 = bsl_r(v266, splat(if v302 { u32::MAX } else { 0 }), splat(if v277 { u32::MAX } else { 0 }));
											v306 = v303;
											break 'b40;
										} else {
											v306 = splat(if v277 { u32::MAX } else { 0 });
											break 'b40;
										}
									}
									'b50: {
										v307 = v306;
										v308 = and_r(v266, v307);
										v309 = any(&v308);
										if v309 {
											v311 = (((v274 as u64)) as *const u32).read_unaligned();
											(((v274 as u64)) as *mut u32).write_unaligned(((v311 | 2u32)));
											break 'b50;
										} else {
											break 'b50;
										}
									}
									v316 = bic_r(v266, v153);
									v317 = any(&v316);
									if v317 {
										v319 = v261.wrapping_add(1u32);
										(v260, v261) = (v316, v319);
										continue 'l21;
									} else {
										(v322, v323) = (v154, 0u32);
										break 'b29;
									}
								} else {
									(v322, v323) = (v154, 0u32);
									break 'b29;
								}
							} else {
								(v322, v323) = (v154, 0u32);
								break 'b29;
							}
						}
						'l29: loop {
							'b43: {
								v324 = any(&v322);
								if v324 {
									v327 = splat(if ((v323 < v167)) { u32::MAX } else { 0 });
									v328 = and_r(v322, v327);
									v329 = any(&v328);
									if v329 {
										'b51: {
											v333 = 2784u32.wrapping_add(16u32.wrapping_mul(v323));
											v337 = (((v166.wrapping_add(((v333.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v338 = (v337 == 0u32);
											v339 = splat(if v338 { u32::MAX } else { 0 });
											v340 = and_r(v328, v339);
											v344 = (((base_on(&v340, (v166.wrapping_add(((v333.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v346 = (v338 & ((v344 > 0u32)));
											if v346 {
												v349 = i23278711ba9bf3df(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v328, v178, v323);
												v350 = bsl_r(v328, splat(if v349 { u32::MAX } else { 0 }), splat(if v346 { u32::MAX } else { 0 }));
												v353 = v350;
												break 'b51;
											} else {
												v353 = splat(if v346 { u32::MAX } else { 0 });
												break 'b51;
											}
										}
										'b62: {
											v354 = v353;
											v355 = and_r(v328, v354);
											v356 = any(&v355);
											if v356 {
												v360 = v166.wrapping_add(((v333.wrapping_add(8u32) as u64)));
												v361 = (((v360 as u64)) as *const u32).read_unaligned();
												(((v360 as u64)) as *mut u32).write_unaligned(((v361 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v366 = bic_r(v328, v153);
										v367 = any(&v366);
										if v367 {
											v369 = v323.wrapping_add(1u32);
											(v322, v323) = (v366, v369);
											continue 'l29;
										} else {
											(v372, v373) = (v154, 0u32);
											break 'b43;
										}
									} else {
										(v372, v373) = (v154, 0u32);
										break 'b43;
									}
								} else {
									(v372, v373) = (v154, 0u32);
									break 'b43;
								}
							}
							'l43: loop {
								'b54: {
									v374 = any(&v372);
									if v374 {
										v379 = splat(if ((v373 < v167)) { u32::MAX } else { 0 });
										v380 = and_r(v372, v379);
										v381 = any(&v380);
										if v381 {
											'b63: {
												v385 = 2784u32.wrapping_add(16u32.wrapping_mul(v373));
												v389 = (((v166.wrapping_add(((v385.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v392 = splat(if ((((v389 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v393 = and_r(v380, v392);
												v394 = any(&v393);
												if v394 {
													(((v166.wrapping_add(((v385.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v403 = bic_r(v380, v153);
											v404 = any(&v403);
											if v404 {
												v406 = v373.wrapping_add(1u32);
												(v372, v373) = (v403, v406);
												continue 'l43;
											} else {
												break 'b54;
											}
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								}
								ib88206dfbdb0fcfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v178);
								(v409, v410, v411, v412, v413, v414, v415) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l61: loop {
									'b72: {
										v416 = any(&v409);
										if v416 {
											v425 = splat(if ((v410 < v167)) { u32::MAX } else { 0 });
											v426 = and_r(v409, v425);
											v427 = any(&v426);
											if v427 {
												'b78: {
													v431 = 2784u32.wrapping_add(16u32.wrapping_mul(v410));
													v434 = (((v166.wrapping_add(((v431 as u64))) as u64)) as *const u32).read_unaligned();
													v438 = (((v166.wrapping_add(((v431.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v442 = (((v166.wrapping_add(((v431.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v444 = splat(if ((v442 != 0u32)) { u32::MAX } else { 0 });
													v445 = and_r(v426, v444);
													v446 = bic_r(v426, v445);
													v447 = bic_r(v446, v153);
													v448 = any(&v447);
													if v448 {
														v451 = ibfb84288b5b7aa9a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v447, v178, v410);
														(v462, v463, v464, v465, v466, v467, v468) = (v447, 0u32, v411, v412, v413, v414, v415);
														'l77: loop {
															v469 = any(&v462);
															if v469 {
																v472 = splat(if ((v463 < v438)) { u32::MAX } else { 0 });
																v473 = and_r(v462, v472);
																v474 = any(&v473);
																if v474 {
																	'b103: {
																		'b99: {
																			v482 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v434.wrapping_add(v463))) as u64))) as u64)) as *const u32).read_unaligned();
																			v486 = (((v166.wrapping_add(((v482.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v488 = splat(if ((v486 == 0u32)) { u32::MAX } else { 0 });
																			v489 = and_r(v473, v488);
																			v490 = bic_r(v473, v489);
																			v492 = splat(if ((v486 == 2u32)) { u32::MAX } else { 0 });
																			v493 = and_r(v490, v492);
																			v494 = bsl_r(v493, splat(3u32 as u32), splat(0u32 as u32));
																			v495 = orr_r(v489, v493);
																			v496 = bic_r(v490, v495);
																			v500 = (((base_on(&v496, (v166.wrapping_add(((v482.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v502 = splat(if ((v500 == 4294967295u32)) { u32::MAX } else { 0 });
																			v503 = bic_r(v496, v502);
																			v506 = (words1(bsl_r(v496, bsl_r(v503, splat(2u32 as u32), splat(1u32 as u32)), v494))[first(&v473) & 7] as u32);
																			if v451 {
																				if ((v506 == 3u32)) {
																					(v515, v516, v517, v518, v519) = (v464, v465, v466, v467, v468);
																					break 'b103;
																				} else {
																					break 'b99;
																				}
																			} else {
																				break 'b99;
																			}
																		}
																		if v474 {
																			'b117: {
																				if ((v506 == 0u32)) {
																					v527 = bsl_r(v473, add_r(v464, splat(1u32 as u32)), v464);
																					(v531, v532, v533, v534) = (v527, v465, v466, v467);
																					break 'b117;
																				} else {
																					if ((v506 == 1u32)) {
																						v538 = bsl_r(v473, add_r(v465, splat(1u32 as u32)), v465);
																						(v531, v532, v533, v534) = (v464, v538, v466, v467);
																						break 'b117;
																					} else {
																						if ((v506 == 2u32)) {
																							v543 = bsl_r(v473, add_r(v466, splat(1u32 as u32)), v466);
																							(v531, v532, v533, v534) = (v464, v465, v543, v467);
																							break 'b117;
																						} else {
																							v546 = bsl_r(v473, add_r(v467, splat(1u32 as u32)), v467);
																							(v531, v532, v533, v534) = (v464, v465, v466, v546);
																							break 'b117;
																						}
																					}
																				}
																			}
																			'b132: {
																				v535 = (v506 == 2u32);
																				if v535 {
																					'b135: {
																						v548 = (cx.fp as u64).wrapping_add(46080);
																						core::ptr::copy((v178 as u64) as *const u8, (v548 as u64) as *mut u8, 24);
																						v550 = v482.wrapping_add(48u32);
																						v551 = (((v548 as u64)) as *const u64).read_unaligned();
																						v555 = (((v551.wrapping_add(((v550.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v556 = (((v548 as u64)) as *const u64).read_unaligned();
																						v560 = (((v556.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v561 = (v555 == v560);
																						v562 = splat(if v561 { u32::MAX } else { 0 });
																						v563 = bic_r(v473, v562);
																						v564 = any(&v563);
																						if v564 {
																							v573 = (((v548 as u64)) as *const u64).read_unaligned();
																							v577 = (((v573.wrapping_add(((v550.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v580 = icf6591b501459128(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v563, v548, v555, v560, ((((v577 & 255u32)) == 255u32)));
																							v581 = bsl_r(v563, splat(if v580 { u32::MAX } else { 0 }), splat(if v561 { u32::MAX } else { 0 }));
																							v584 = v581;
																							break 'b135;
																						} else {
																							v584 = splat(if v561 { u32::MAX } else { 0 });
																							break 'b135;
																						}
																					}
																					v585 = bsl_r(v473, v584, splat(if v535 { u32::MAX } else { 0 }));
																					v567 = v585;
																					break 'b132;
																				} else {
																					v567 = splat(if v535 { u32::MAX } else { 0 });
																					break 'b132;
																				}
																			}
																			v568 = v567;
																			v569 = and_r(v473, v568);
																			v571 = bsl_r(v569, add_r(v468, splat(1u32 as u32)), v468);
																			(v515, v516, v517, v518, v519) = (v531, v532, v533, v534, v571);
																			break 'b103;
																		} else {
																			(v515, v516, v517, v518, v519) = (v464, v465, v466, v467, v468);
																			break 'b103;
																		}
																	}
																	v520 = bic_r(v473, v153);
																	v521 = any(&v520);
																	if v521 {
																		v587 = v463.wrapping_add(1u32);
																		(v462, v463, v464, v465, v466, v467, v468) = (v520, v587, v515, v516, v517, v518, v519);
																		continue 'l77;
																	} else {
																		(v454, v455, v456, v457, v458) = (v515, v516, v517, v518, v519);
																		break 'b78;
																	}
																} else {
																	(v454, v455, v456, v457, v458) = (v464, v465, v466, v467, v468);
																	break 'b78;
																}
															} else {
																(v454, v455, v456, v457, v458) = (v464, v465, v466, v467, v468);
																break 'b78;
															}
														}
													} else {
														(v454, v455, v456, v457, v458) = (v411, v412, v413, v414, v415);
														break 'b78;
													}
												}
												v459 = bic_r(v426, v153);
												v460 = any(&v459);
												if v460 {
													v590 = v410.wrapping_add(1u32);
													(v409, v410, v411, v412, v413, v414, v415) = (v459, v590, v454, v455, v456, v457, v458);
													continue 'l61;
												} else {
													(v418, v419, v420, v421, v422) = (v454, v455, v456, v458, v457);
													break 'b72;
												}
											} else {
												(v418, v419, v420, v421, v422) = (v411, v412, v413, v415, v414);
												break 'b72;
											}
										} else {
											(v418, v419, v420, v421, v422) = (v411, v412, v413, v415, v414);
											break 'b72;
										}
									}
									if v155 {
										v594 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v418));
										v596 = add_r(v594, mul_r(splat(4u32 as u32), v419));
										v598 = add_r(v596, mul_r(splat(4u32 as u32), v420));
										(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v421, splat(0u32 as u32));
										'l79: loop {
											'b90: {
												v615 = any(&v601);
												if v615 {
													v626 = splat(if ((v602 < v167)) { u32::MAX } else { 0 });
													v627 = and_r(v601, v626);
													v628 = any(&v627);
													if v628 {
														'b100: {
															v632 = 2784u32.wrapping_add(16u32.wrapping_mul(v602));
															v635 = (((v166.wrapping_add(((v632 as u64))) as u64)) as *const u32).read_unaligned();
															v639 = (((v166.wrapping_add(((v632.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v643 = (((v166.wrapping_add(((v632.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v645 = splat(if ((v643 != 0u32)) { u32::MAX } else { 0 });
															v646 = and_r(v627, v645);
															v647 = any(&v646);
															if v647 {
																v651 = bsl_r(v646, add_r(v603, splat(1u32 as u32)), v603);
																v652 = ib72d901280fd4dac(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 0u32);
																v653 = (v652 as i32);
																v654 = ib72d901280fd4dac(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v646, v91, v163, v602, 1u32);
																v655 = (v654 as u32);
																v656 = ceq_r(v604, splat(0u32 as u32));
																v658 = orr_r(v656, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v653 as u32).0[r]), vreinterpretq_s32_u32(v605.0[r])))));
																v659 = ceq_r(splat(v653 as u32), v605);
																v663 = orr_r(v658, and_r(v659, clt_r(splat(v655 as u32), v606)));
																v664 = and_r(v646, v663);
																v665 = bsl_r(v664, splat(v653 as u32), v605);
																v666 = bsl_r(v664, splat(v655 as u32), v606);
																v667 = bsl_r(v664, splat(v643 as u32), v604);
																(v670, v671, v672, v673, v674) = (v646, v651, v667, v665, v666);
																break 'b100;
															} else {
																(v670, v671, v672, v673, v674) = (v59, v603, v604, v605, v606);
																break 'b100;
															}
														}
														'b114: {
															v675 = bic_r(v627, v670);
															v676 = bic_r(v675, v153);
															v677 = any(&v676);
															if v677 {
																v679 = ibfb84288b5b7aa9a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v676, v178, v602);
																(v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v676, 0u32, v607, v608, v609, v610, v611, v612, v613, v614);
																'l113: loop {
																	v703 = any(&v693);
																	if v703 {
																		v706 = splat(if ((v694 < v639)) { u32::MAX } else { 0 });
																		v707 = and_r(v693, v706);
																		v708 = any(&v707);
																		if v708 {
																			'b139: {
																				'b138: {
																					v711 = v635.wrapping_add(v694);
																					v716 = (((v166.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v711)) as u64))) as u64)) as *const u32).read_unaligned();
																					v720 = (((v166.wrapping_add(((v716.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v721 = v716.wrapping_add(48u32);
																					v725 = (((v166.wrapping_add(((v716.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v727 = splat(if ((v725 == 0u32)) { u32::MAX } else { 0 });
																					v728 = and_r(v707, v727);
																					v729 = bic_r(v707, v728);
																					v731 = splat(if ((v725 == 2u32)) { u32::MAX } else { 0 });
																					v732 = and_r(v729, v731);
																					v733 = bsl_r(v732, splat(3u32 as u32), splat(0u32 as u32));
																					v734 = orr_r(v728, v732);
																					v735 = bic_r(v729, v734);
																					v739 = (((base_on(&v735, (v166.wrapping_add(((v716.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v741 = splat(if ((v739 == 4294967295u32)) { u32::MAX } else { 0 });
																					v742 = bic_r(v735, v741);
																					v745 = (words1(bsl_r(v735, bsl_r(v742, splat(2u32 as u32), splat(1u32 as u32)), v733))[first(&v707) & 7] as u32);
																					if v679 {
																						if ((v745 == 3u32)) {
																							(v754, v755, v756, v757, v758, v759, v760, v761) = (v695, v696, v697, v698, v699, v700, v701, v702);
																							break 'b139;
																						} else {
																							break 'b138;
																						}
																					} else {
																						break 'b138;
																					}
																				}
																				if v708 {
																					v766 = (v716.wrapping_add(8u32) as u64);
																					v768 = (((v166.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																					(v771, v772, v773) = (v707, 0u32, splat(4294967295u32 as u32));
																					'l144: loop {
																						'b149: {
																							v774 = any(&v771);
																							if v774 {
																								'b150: {
																									v802 = (v772 < 8u32);
																									if v802 {
																										v806 = bsl_r(v771, ceq_r(v773, splat(4294967295u32 as u32)), splat(if v802 { u32::MAX } else { 0 }));
																										v809 = v806;
																										break 'b150;
																									} else {
																										v809 = splat(if v802 { u32::MAX } else { 0 });
																										break 'b150;
																									}
																								}
																								v810 = v809;
																								v811 = and_r(v771, v810);
																								v812 = any(&v811);
																								if v812 {
																									'b163: {
																										v814 = (v768 != 0u32);
																										if v814 {
																											v822 = (((v166.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v772))) as u64))) as u64)) as *const u32).read_unaligned();
																											v824 = bsl_r(v811, splat(if ((v822 == v768)) { u32::MAX } else { 0 }), splat(if v814 { u32::MAX } else { 0 }));
																											v827 = v824;
																											break 'b163;
																										} else {
																											v827 = splat(if v814 { u32::MAX } else { 0 });
																											break 'b163;
																										}
																									}
																									v828 = v827;
																									v829 = and_r(v811, v828);
																									v830 = bsl_r(v829, splat(v772 as u32), v773);
																									v831 = bic_r(v811, v153);
																									v832 = any(&v831);
																									if v832 {
																										v834 = v772.wrapping_add(1u32);
																										(v771, v772, v773) = (v831, v834, v830);
																										continue 'l144;
																									} else {
																										v776 = v830;
																										break 'b149;
																									}
																								} else {
																									v776 = v773;
																									break 'b149;
																								}
																							} else {
																								v776 = v773;
																								break 'b149;
																							}
																						}
																						'b155: {
																							v777 = bic_r(v707, v153);
																							if any(&v777) { (((v166.wrapping_add(((v716.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v776)[last(&v777)] as u32)); }
																							v782 = ceq_r(v776, splat(4294967295u32 as u32));
																							v783 = (v745 == 0u32);
																							v785 = and_r(v782, splat(if v783 { u32::MAX } else { 0 }));
																							v786 = and_r(v777, v785);
																							v788 = bsl_r(v786, add_r(v695, splat(1u32 as u32)), v695);
																							v791 = v166.wrapping_add(((v716.wrapping_add(28u32) as u64)));
																							v792 = (((base_on(&v777, (v791 as u64)) as u64)) as *const u32).read_unaligned();
																							v794 = cgt_r(splat(v792 as u32), v696);
																							v795 = and_r(v777, v794);
																							v796 = (((base_on(&v795, (v791 as u64)) as u64)) as *const u32).read_unaligned();
																							v797 = bsl_r(v795, splat(v796 as u32), v696);
																							v798 = i4303372a4970c113(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v777, v166, v716);
																							v800 = bsl_r(v777, add_r(v697, splat(v798 as u32)), v697);
																							if v783 {
																								v838 = bsl_r(v777, add_r(v698, splat(1u32 as u32)), v698);
																								v840 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v698));
																								{ let i = words1(v840); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v838, v699, v700, v701, v702);
																								break 'b155;
																							} else {
																								if ((v745 == 1u32)) {
																									v854 = bsl_r(v777, add_r(v699, splat(1u32 as u32)), v699);
																									v856 = add_r(v594, mul_r(splat(4u32 as u32), v699));
																									{ let i = words1(v856); stj_u32(v777, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v847, v848, v849, v850, v851) = (v698, v854, v700, v701, v702);
																									break 'b155;
																								} else {
																									'b168: {
																										v861 = (v745 == 2u32);
																										if v861 {
																											'b174: {
																												v863 = (cx.fp as u64).wrapping_add(46080);
																												if any(&v777) { core::ptr::copy((v178 as u64) as *const u8, (v863 as u64) as *mut u8, 24); }
																												v865 = (((base_on(&v777, (v863 as u64)) as u64)) as *const u64).read_unaligned();
																												v869 = (((base_on(&v777, (v865.wrapping_add(((v721.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v870 = (((base_on(&v777, (v863 as u64)) as u64)) as *const u64).read_unaligned();
																												v872 = (((base_on(&v777, (v870.wrapping_add(v766) as u64)) as u64)) as *const u32).read_unaligned();
																												v873 = (v869 == v872);
																												v874 = splat(if v873 { u32::MAX } else { 0 });
																												v875 = bic_r(v777, v874);
																												v876 = any(&v875);
																												if v876 {
																													v885 = (((v863 as u64)) as *const u64).read_unaligned();
																													v889 = (((v885.wrapping_add(((v721.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																													v892 = icf6591b501459128(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v875, v863, v869, v872, ((((v889 & 255u32)) == 255u32)));
																													v893 = bsl_r(v875, splat(if v892 { u32::MAX } else { 0 }), splat(if v873 { u32::MAX } else { 0 }));
																													v896 = v893;
																													break 'b174;
																												} else {
																													v896 = splat(if v873 { u32::MAX } else { 0 });
																													break 'b174;
																												}
																											}
																											v897 = bsl_r(v777, v896, splat(if v861 { u32::MAX } else { 0 }));
																											v879 = v897;
																											break 'b168;
																										} else {
																											v879 = splat(if v861 { u32::MAX } else { 0 });
																											break 'b168;
																										}
																									}
																									'b181: {
																										v880 = v879;
																										v881 = and_r(v777, v880);
																										v882 = bic_r(v777, v880);
																										v883 = any(&v881);
																										if v883 {
																											v900 = bsl_r(v881, add_r(v700, splat(1u32 as u32)), v700);
																											v902 = add_r(v596, mul_r(splat(4u32 as u32), v700));
																											{ let i = words1(v902); stj_u32(v881, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v908 = v900;
																											break 'b181;
																										} else {
																											v908 = v700;
																											break 'b181;
																										}
																									}
																									v909 = any(&v882);
																									if v909 {
																										if v861 {
																											v914 = bsl_r(v882, add_r(v701, splat(1u32 as u32)), v701);
																											v916 = add_r(v596, mul_r(splat(4u32 as u32), v701));
																											{ let i = words1(v916); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v914, v702);
																											break 'b155;
																										} else {
																											v922 = bsl_r(v882, add_r(v702, splat(1u32 as u32)), v702);
																											v924 = add_r(v598, mul_r(splat(4u32 as u32), v702));
																											{ let i = words1(v924); stj_u32(v882, splat(v711 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v847, v848, v849, v850, v851) = (v698, v699, v908, v701, v922);
																											break 'b155;
																										}
																									} else {
																										(v847, v848, v849, v850, v851) = (v698, v699, v908, v701, v702);
																										break 'b155;
																									}
																								}
																							}
																						}
																						(v929, v930, v931) = (v777, 0u32, splat(v721 as u32));
																						'l160: loop {
																							'b173: {
																								v932 = any(&v929);
																								if v932 {
																									v937 = splat(if ((v930 < v720)) { u32::MAX } else { 0 });
																									v938 = and_r(v929, v937);
																									v939 = any(&v938);
																									if v939 {
																										v942 = add_r(v931, splat(8u32 as u32));
																										v945 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v938, v942), 1);
																										v950 = bsl_r(v938, add_r(v931, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v945)))), v931);
																										v951 = bic_r(v938, v153);
																										v952 = any(&v951);
																										if v952 {
																											v955 = v930.wrapping_add(1u32);
																											(v929, v930, v931) = (v951, v955, v950);
																											continue 'l160;
																										} else {
																											v934 = v950;
																											break 'b173;
																										}
																									} else {
																										v934 = v931;
																										break 'b173;
																									}
																								} else {
																									v934 = v931;
																									break 'b173;
																								}
																							}
																							if v679 {
																								v958 = add_r(v934, splat(12u32 as u32));
																								v960 = add64(splat64(v166 as u64), cat_w(v958, R([vdupq_n_u32(0); 1])));
																								v961 = ld_u32(base_on(&v777, 0u64.wrapping_add((v166 as u64))), ix_on(v777, v958), 1);
																								{ let i = words1(v958); stj_u32(v777, orr_r(v961, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v788, v797, v800, v847, v848, v849, v850, v851);
																								break 'b139;
																							} else {
																								(v754, v755, v756, v757, v758, v759, v760, v761) = (v788, v797, v800, v847, v848, v849, v850, v851);
																								break 'b139;
																							}
																						}
																					}
																				} else {
																					(v754, v755, v756, v757, v758, v759, v760, v761) = (v695, v696, v697, v698, v699, v700, v701, v702);
																					break 'b139;
																				}
																			}
																			v762 = bic_r(v707, v153);
																			v763 = any(&v762);
																			if v763 {
																				v966 = v694.wrapping_add(1u32);
																				(v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v762, v966, v754, v755, v756, v757, v758, v759, v760, v761);
																				continue 'l113;
																			} else {
																				(v682, v683, v684, v685, v686, v687, v688, v689) = (v754, v755, v756, v757, v758, v759, v760, v761);
																				break 'b114;
																			}
																		} else {
																			(v682, v683, v684, v685, v686, v687, v688, v689) = (v695, v696, v697, v698, v699, v700, v701, v702);
																			break 'b114;
																		}
																	} else {
																		(v682, v683, v684, v685, v686, v687, v688, v689) = (v695, v696, v697, v698, v699, v700, v701, v702);
																		break 'b114;
																	}
																}
															} else {
																(v682, v683, v684, v685, v686, v687, v688, v689) = (v607, v608, v609, v610, v611, v612, v613, v614);
																break 'b114;
															}
														}
														v690 = bic_r(v627, v153);
														v691 = any(&v690);
														if v691 {
															v969 = v602.wrapping_add(1u32);
															(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614) = (v690, v969, v671, v672, v673, v674, v682, v683, v684, v685, v686, v687, v688, v689);
															continue 'l79;
														} else {
															(v617, v618, v619, v620, v621, v622, v623) = (v671, v683, v682, v684, v672, v673, v674);
															break 'b90;
														}
													} else {
														(v617, v618, v619, v620, v621, v622, v623) = (v603, v608, v607, v609, v604, v605, v606);
														break 'b90;
													}
												} else {
													(v617, v618, v619, v620, v621, v622, v623) = (v603, v608, v607, v609, v604, v605, v606);
													break 'b90;
												}
											}
											if v155 {
												'b108: {
													v972 = v166.wrapping_add(476u64);
													v973 = i75575d606b5928f2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v154, v166, v167);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v617)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v618)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v154)] as u32));
													(((v170 as u64)) as *mut u32).write_unaligned(v171);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v594)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v596)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v598)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v154)] as u32));
													(((v166.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v154)] as u32));
													v1001 = cne_r(v621, splat(0u32 as u32));
													v1002 = and_r(v154, v1001);
													v1003 = any(&v1002);
													if v1003 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v1002)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v622)[last(&v1002)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v623)[last(&v1002)] as u32));
														break 'b108;
													} else {
														break 'b108;
													}
												}
												v1014 = v116.wrapping_add(412u64);
												v1015 = (((v179 as u64)) as *const u32).read_unaligned();
												(((v1014 as u64)) as *mut u32).write_unaligned(v1015.wrapping_sub(320u32));
												v1019 = cne_r(v617, splat(0u32 as u32));
												v1020 = and_r(v154, v1019);
												v1021 = any(&v1020);
												if v1021 {
													v1023 = v116.wrapping_add(360u64);
													(((v1023 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v621))[last(&v1020)] as u32));
													return ;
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaed23c6a15af1a49(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8112);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8116);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8120);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8124);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8128);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8132);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8136);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8140);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8144);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(14848);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaedf3af0310d08cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef9cb2b22e0f242(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (cx.fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (cx.fp as u64).wrapping_add(1536);
		v17 = ibe1e3f7800f530fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = ibe1e3f7800f530fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

