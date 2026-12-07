//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_adds`, called.
pub(super) unsafe extern "C" fn ia082a80a7c2c6c4c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v97: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v61: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v92: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v104: u64;
	let mut v110: i32;
	let mut v111: bool;
	let mut v112: bool;
	let mut v84: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v179: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v191: u64;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v142: i64;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v168: u32;
	let mut v213: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v160: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v235: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: R<4>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v270: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v262: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v23, v24, v25, v26) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v35 = clt_r(splat(v24 as u32), a5);
				v36 = and_r(v23, v35);
				v37 = any(&v36);
				if v37 {
					'b12: {
						if v37 {
							(v42, v43, v44) = (v36, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v45 = v43;
									v46 = and_r(v42, v45);
									v47 = any(&v46);
									if v47 {
										v61 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v62 = 8u32.wrapping_mul(v44);
										v66 = (((a1.wrapping_add(((v61.wrapping_add(v62) as u64))) as u64)) as *const u64).read_unaligned();
										v67 = (v66 as i64);
										v70 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v62 as u32));
										v73 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v70), 1);
										v76 = bsl_r(v46, eq64(splat64(v67 as u64), v73), v43);
										v79 = v76;
										break 'b23;
									} else {
										v79 = v43;
										break 'b23;
									}
								}
								v80 = bsl_r(v42, v79, v43);
								v81 = bic_r(v42, v25);
								v82 = any(&v81);
								if v82 {
									v84 = v44.wrapping_add(1u32);
									if v82 {
										if ((v84 < 4u32)) {
											(v42, v43, v44) = (v81, v80, v84);
											continue 'l11;
										} else {
											v49 = v80;
											break 'b12;
										}
									} else {
										v49 = v80;
										break 'b12;
									}
								} else {
									v49 = v80;
									break 'b12;
								}
							}
						} else {
							v49 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v50 = bic_r(v36, v25);
					v51 = v49;
					v52 = and_r(v50, v51);
					v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v26);
					v54 = orr_r(v25, v52);
					v55 = bic_r(v36, v54);
					v56 = any(&v55);
					if v56 {
						v92 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26) = (v55, v92, v54, v53);
						continue 'l1;
					} else {
						(v29, v30) = (v54, v53);
						break 'b6;
					}
				} else {
					(v29, v30) = (v25, v26);
					break 'b6;
				}
			} else {
				(v29, v30) = (v25, v26);
				break 'b6;
			}
		}
		'b15: {
			v31 = bic_r(v4, v29);
			v32 = any(&v31);
			if v32 {
				'b22: {
					if v32 {
						if ((0u32 < a3)) {
							(v99, v100, v101, v102) = (v31, 0u32, v29, v30);
							'l24: loop {
								'b36: {
									v104 = (((base_on(&v99, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v110 = (((base_on(&v99, (a2.wrapping_add(((v104.wrapping_add(4u64.wrapping_mul(((v100 as u64)))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v111 = (v110 > (0i64 as i32));
									v112 = any(&v99);
									if v112 {
										(v124, v125, v126) = (v99, splat(if v111 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v127 = v125;
												v128 = and_r(v124, v127);
												v129 = any(&v128);
												if v129 {
													v142 = i1f8f171825f4db07(cx, fp.wrapping_add(32768), v128[0], v128[1], a2, v100, v126);
													v144 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v145 = 8u32.wrapping_mul(v126);
													v146 = add_r(v144, splat(v145 as u32));
													v149 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v128, v146), 1);
													v152 = bsl_r(v128, eq64(splat64(v142 as u64), v149), v125);
													v155 = v152;
													break 'b46;
												} else {
													v155 = v125;
													break 'b46;
												}
											}
											v156 = bsl_r(v124, v155, v125);
											v157 = bic_r(v124, v101);
											v158 = any(&v157);
											if v158 {
												v160 = v126.wrapping_add(1u32);
												if v158 {
													if ((v160 < 4u32)) {
														(v124, v125, v126) = (v157, v156, v160);
														continue 'l35;
													} else {
														v131 = v156;
														break 'b36;
													}
												} else {
													v131 = v156;
													break 'b36;
												}
											} else {
												v131 = v156;
												break 'b36;
											}
										}
									} else {
										v131 = splat(if v111 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v132 = bic_r(v99, v101);
								v133 = v131;
								v134 = and_r(v132, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v102);
								v136 = orr_r(v101, v134);
								v137 = bic_r(v99, v136);
								v138 = any(&v137);
								if v138 {
									v168 = v100.wrapping_add(1u32);
									if v138 {
										if ((v168 < a3)) {
											(v99, v100, v101, v102) = (v137, v168, v136, v135);
											continue 'l24;
										} else {
											(v114, v115) = (v136, v135);
											break 'b22;
										}
									} else {
										(v114, v115) = (v136, v135);
										break 'b22;
									}
								} else {
									(v114, v115) = (v136, v135);
									break 'b22;
								}
							}
						} else {
							(v114, v115) = (v29, v30);
							break 'b22;
						}
					} else {
						(v114, v115) = (v29, v30);
						break 'b22;
					}
				}
				v116 = bic_r(v31, v114);
				v117 = any(&v116);
				if v117 {
					if ((a4 == 4294967295u32)) {
						v179 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v115);
						v97 = v179;
						break 'b15;
					} else {
						if v117 {
							v182 = fla((fp as u64).wrapping_add(6912), 384);
							v184 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v185 = add_r(v184, splat(0u32 as u32));
							v188 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v185), 1);
							v189 = v188;
							v190 = (fp as u64).wrapping_add(39168);
							v191 = (fp as u64).wrapping_add(94720);
							iba8aa90b6360e46e(cx, fp.wrapping_add(76288), v116[0], v116[1], a0, a4, v190.wrapping_sub(v191));
							v194 = fla((fp as u64).wrapping_add(39472), 384);
							stj_u32(v116, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(39472)).wrapping_add(j as u64 * 384)) as *mut u8);
							v196 = fla((fp as u64).wrapping_add(39448), 384);
							stj_u64(v116, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(39448)).wrapping_add(j as u64 * 384)) as *mut u8);
							v198 = fla((fp as u64).wrapping_add(39432), 384);
							stj_u64(v116, v189, |j| (((fp as u64).wrapping_add(39432)).wrapping_add(j as u64 * 384)) as *mut u8);
							v200 = fla((fp as u64).wrapping_add(39168), 384);
							v201 = fla((fp as u64).wrapping_add(64000), 4);
							v203 = fla((fp as u64).wrapping_add(19200), 4);
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(39168), &v116, 384);
							v206 = i287fc33d2de4e71c(cx, fp.wrapping_add(32768), v116[0], v116[1], v182[0], v182[1], v182[2], v182[3]);
							(v209, v210, v211, v212) = (v116, v206, v114, v115);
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
																v246 = i267563597462cdb0(cx, fp.wrapping_add(32768), v232[0], v232[1], a0, a4, v210[0], v210[1], v230);
																v247 = 8u32.wrapping_mul(v230);
																v248 = add_r(v184, splat(v247 as u32));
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
												v270 = i287fc33d2de4e71c(cx, fp.wrapping_add(32768), v241[0], v241[1], v182[0], v182[1], v182[2], v182[3]);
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
								v217 = bic_r(v116, v215);
								v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v216);
								v97 = v218;
								break 'b15;
							}
						} else {
							v97 = v115;
							break 'b15;
						}
					}
				} else {
					v97 = v115;
					break 'b15;
				}
			} else {
				v97 = v30;
				break 'b15;
			}
		}
		return v97;
	}
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn ia0b29f73ca928987(cx: Cx) {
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
	i3a68aea2855b8d00(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `intern_made_scan`'s chunk of every lane.
pub(super) unsafe fn ia0bffc24da949961(cx: Cx) {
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
	i3987cbc4b1ba9270(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `chg_parts`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ia0d64db89cf22606(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v56: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: bool;
	let mut v119: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v128: bool;
	let mut v92: u32;
	let mut v100: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: bool;
	let mut v81: bool;
	let mut v111: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v132: bool;
	let mut v167: u64;
	let mut v168: u32;
	let mut v202: u32;
	let mut v210: u32;
	let mut v188: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v229: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v234: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v625: u32;
	let mut v247: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: u32;
	let mut v260: R<2>;
	let mut v265: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<4>;
	let mut v633: u64;
	let mut v327: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<4>;
	let mut v634: u64;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v635: u64;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v378: R<2>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v388: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v500: R<2>;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v417: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v433: R<2>;
	let mut v440: R<2>;
	let mut v447: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v458: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v545: R<2>;
	let mut v553: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v621: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v491: R<2>;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v592: R<2>;
	let mut v594: R<4>;
	let mut v595: R<2>;
	'b4: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v22 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v22);
		if v28 {
			v30 = 0u32;
			'l3: loop {
				v31 = 2u32.wrapping_mul(v25);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(3u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v31.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v30))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v56 = any(&v0);
				if v56 {
					v61 = v30.wrapping_add(1u32);
					if v56 {
						if ((v61 < v22)) {
							v30 = v61;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'b12: {
		if v28 {
			v69 = 0u32;
			'l11: loop {
				'b19: {
					v71 = 2560u32.wrapping_add(24u32.wrapping_mul(v69));
					v75 = (((v23.wrapping_add(((v71.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v75 == 0u32);
					if v76 {
						v86 = (((v23.wrapping_add(((v71.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v87 = (v86 > 0u32);
						v90 = v87;
						break 'b19;
					} else {
						v90 = v76;
						break 'b19;
					}
				}
				'b28: {
					if v90 {
						v92 = 2u32.wrapping_mul(v25);
						v100 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v69))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v92.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v100))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v81 = any(&v0);
				if v81 {
					v111 = v69.wrapping_add(1u32);
					if v81 {
						if ((v111 < v22)) {
							v69 = v111;
							continue 'l11;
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
	}
	'b21: {
		if v28 {
			v119 = 0u32;
			'l20: loop {
				'b29: {
					v121 = 2560u32.wrapping_add(24u32.wrapping_mul(v119));
					v125 = (((v23.wrapping_add(((v121.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v125 == 0u32);
					if v126 {
						v137 = (((v23.wrapping_add(((v121.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v138 = (v137 > 0u32);
						v141 = v138;
						break 'b29;
					} else {
						v141 = v126;
						break 'b29;
					}
				}
				'b40: {
					if ((!v141)) {
						break 'b40;
					} else {
						'b48: {
							v145 = 2u32.wrapping_mul(v25);
							v153 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v119))) as u64))) as u64)) as *const u32).read_unaligned();
							v157 = (((v23.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v157 & 2u32)) != 0u32)) {
								v167 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
								v168 = (((v167 as u64)) as *const u32).read_unaligned();
								(((v167 as u64)) as *mut u32).write_unaligned(((v168 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v157 & 1u32)) != 0u32)) {
							v182 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v145.wrapping_add(v22.wrapping_mul(6u32)).wrapping_add(v153))) as u64)));
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							(((v182 as u64)) as *mut u32).write_unaligned(((v183 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v132 = any(&v0);
				if v132 {
					v188 = v119.wrapping_add(1u32);
					if v132 {
						if ((v188 < v22)) {
							v119 = v188;
							continue 'l20;
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				} else {
					break 'b21;
				}
			}
		} else {
			break 'b21;
		}
	}
	v128 = any(&v0);
	if v128 {
		if v128 {
			if v28 {
				(v198, v199, v200, v201) = (0u32, splat(0u32 as u32), splat(0u32 as u32), splat(v18 as u32));
				'l43: loop {
					'b55: {
						v202 = 2u32.wrapping_mul(v25);
						v210 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(0u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v210 != v198)) {
							(v217, v218, v219) = (v199, v200, v201);
							break 'b55;
						} else {
							v229 = (((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v202.wrapping_add(v22.wrapping_mul(2u32)).wrapping_add(v198))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v229 == 0u32)) {
								(v217, v218, v219) = (v199, v200, v201);
								break 'b55;
							} else {
								v234 = v202.wrapping_add(v22.wrapping_mul(3u32));
								v239 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v234.wrapping_add(v198))) as u64)));
								v240 = (((v239 as u64)) as *const u32).read_unaligned();
								if ((v240 != 4294967295u32)) {
									(v217, v218, v219) = (v199, v200, v201);
									break 'b55;
								} else {
									if v128 {
										(((v239 as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v0)] as u32));
										v247 = v202.wrapping_add(v22.wrapping_mul(4u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v247.wrapping_add(v198))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v199)[last(&v0)] as u32));
										v254 = add_r(v199, splat(1u32 as u32));
										v255 = add_r(v200, splat(1u32 as u32));
										v257 = v202.wrapping_add(v22.wrapping_mul(7u32));
										v260 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v200)));
										{ let i = words2(v260); stj_u32(v0, splat(v198 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v265 = v202.wrapping_add(v22.wrapping_mul(6u32));
										v270 = v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v265.wrapping_add(v198))) as u64)));
										v271 = (((v270 as u64)) as *const u32).read_unaligned();
										(((v270 as u64)) as *mut u32).write_unaligned(((v271 | 1u32)));
										v275 = v202.wrapping_add(v22.wrapping_mul(8u32));
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v198);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v23.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v275.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										(v302, v303, v304, v305, v306) = (v0, splat(1u32 as u32), v254, v255, v201);
										'l70: loop {
											v307 = any(&v302);
											if v307 {
												v310 = cgt_r(v303, splat(0u32 as u32));
												v311 = and_r(v302, v310);
												v312 = any(&v311);
												if v312 {
													'b79: {
														v316 = mul_r(splat(4u32 as u32), sub_r(v303, splat(1u32 as u32)));
														v319 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v316)));
														v322 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v319), 1);
														v323 = fla((fp as u64).wrapping_add(2304), 4);
														v633 = (fp as u64).wrapping_add(2304);
														v327 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(1u32 as u32)))));
														v329 = add64(splat64(v23 as u64), cat_w(v327, R([vdupq_n_u32(0); 2])));
														v330 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v327), 1);
														{ let v = v330; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v311, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v332 = fla((fp as u64).wrapping_add(2560), 4);
														v634 = (fp as u64).wrapping_add(2560);
														v336 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(2u32 as u32)))));
														v338 = add64(splat64(v23 as u64), cat_w(v336, R([vdupq_n_u32(0); 2])));
														v339 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v336), 1);
														{ let v = v339; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v311, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v341 = fla((fp as u64).wrapping_add(2816), 4);
														v635 = (fp as u64).wrapping_add(2816);
														v345 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v316, splat(3u32 as u32)))));
														v347 = add64(splat64(v23 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
														v348 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v311, v345), 1);
														{ let v = v348; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v311, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v350 = { let c0: R<4> = splat64(a0 as u64); i82a91a353714b704(cx, fp.wrapping_add(4608), v311[0], v311[1], c0[0], c0[1], c0[2], c0[3], v633, v634, v635) };
														v351 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2304)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v327); stj_u32(v311, v351, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v353 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2560)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v336); stj_u32(v311, v353, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v355 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
														{ let i = words2(v345); stj_u32(v311, v355, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v358 = cne_r(v350, splat(4294967295u32 as u32));
														v359 = and_r(v311, v358);
														v360 = any(&v359);
														if v360 {
															'b80: {
																v364 = ceq_r(v350, v322);
																v365 = and_r(v359, v364);
																v366 = any(&v365);
																if v366 {
																	v378 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																	v380 = add64(splat64(v23 as u64), cat_w(v378, R([vdupq_n_u32(0); 2])));
																	v381 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v365, v378), 1);
																	{ let i = words2(v378); stj_u32(v365, orr_r(v381, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															'b87: {
																v388 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v350)));
																v390 = add64(splat64(v23 as u64), cat_w(v388, R([vdupq_n_u32(0); 2])));
																v391 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v359, v388), 1);
																v393 = ceq_r(v391, splat(4294967295u32 as u32));
																v394 = and_r(v359, v393);
																v395 = bic_r(v359, v393);
																v396 = any(&v394);
																if v396 {
																	{ let i = words2(v388); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v401 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v350)));
																	{ let i = words2(v401); stj_u32(v394, v304, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v406 = bsl_r(v394, add_r(v304, splat(1u32 as u32)), v304);
																	v408 = bsl_r(v394, add_r(v305, splat(1u32 as u32)), v305);
																	v411 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v305)));
																	{ let i = words2(v411); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v417 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v419 = add64(splat64(v23 as u64), cat_w(v417, R([vdupq_n_u32(0); 2])));
																	v420 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v394, v417), 1);
																	{ let i = words2(v417); stj_u32(v394, orr_r(v420, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v423 = mul_r(splat(4u32 as u32), v303);
																	v426 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), v423)));
																	{ let i = words2(v426); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v433 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(1u32 as u32)))));
																	{ let i = words2(v433); stj_u32(v394, v350, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v440 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(2u32 as u32)))));
																	{ let i = words2(v440); stj_u32(v394, splat(0u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v447 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), add_r(v423, splat(3u32 as u32)))));
																	{ let i = words2(v447); stj_u32(v394, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v452 = bsl_r(v394, add_r(v303, splat(1u32 as u32)), v303);
																	(v455, v456, v457) = (v408, v452, v406);
																	break 'b87;
																} else {
																	(v455, v456, v457) = (v305, v303, v304);
																	break 'b87;
																}
															}
															v458 = any(&v395);
															if v458 {
																'b103: {
																	v462 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v350)));
																	v465 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v395, v462), 1);
																	v467 = cne_r(and_r(v465, splat(1u32 as u32)), splat(0u32 as u32));
																	v468 = v467;
																	v469 = and_r(v395, v468);
																	v470 = any(&v469);
																	if v470 {
																		v473 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v388), 1);
																		v476 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																		v479 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v469, v476), 1);
																		v481 = bsl_r(v469, clt_r(v473, v479), v467);
																		v484 = v481;
																		break 'b103;
																	} else {
																		v484 = v467;
																		break 'b103;
																	}
																}
																v485 = v484;
																v486 = and_r(v395, v485);
																v487 = any(&v486);
																if v487 {
																	v491 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
																	v493 = add64(splat64(v23 as u64), cat_w(v491, R([vdupq_n_u32(0); 2])));
																	v494 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v486, v388), 1);
																	{ let i = words2(v491); stj_u32(v486, v494, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																} else {
																	(v369, v370, v371, v372) = (v359, v455, v456, v457);
																	break 'b79;
																}
															} else {
																(v369, v370, v371, v372) = (v359, v455, v456, v457);
																break 'b79;
															}
														} else {
															(v369, v370, v371, v372) = (v3, v305, v303, v304);
															break 'b79;
														}
													}
													v373 = bic_r(v311, v369);
													v374 = any(&v373);
													if v374 {
														'b89: {
															v500 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v322)));
															v502 = add64(splat64(v23 as u64), cat_w(v500, R([vdupq_n_u32(0); 2])));
															v503 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v500), 1);
															v506 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v234 as u32), v322)));
															v509 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v373, v506), 1);
															v511 = ceq_r(v503, v509);
															v512 = and_r(v373, v511);
															v513 = any(&v512);
															if v513 {
																(v527, v528, v529, v530) = (v512, v370, v306, splat(0u32 as u32));
																'l88: loop {
																	'b100: {
																		v531 = sub_r(v528, splat(1u32 as u32));
																		v532 = bsl_r(v527, v531, v528);
																		v535 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v257 as u32), v531)));
																		v538 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v535), 1);
																		v539 = bsl_r(v527, v538, v529);
																		v542 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v539)));
																		v544 = add64(splat64(v23 as u64), cat_w(v542, R([vdupq_n_u32(0); 2])));
																		v545 = ld_u32(base_on(&v527, 0u64.wrapping_add((v23 as u64))), ix_on(v527, v542), 1);
																		{ let i = words2(v542); stj_u32(v527, and_r(v545, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v553 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v202.wrapping_add(v22.wrapping_mul(5u32)) as u32), v539)));
																		{ let i = words2(v553); stj_u32(v527, v322, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v558 = bsl_r(v527, add_r(v530, splat(1u32 as u32)), v530);
																		v559 = any(&v527);
																		if v559 {
																			v567 = cne_r(v539, v322);
																			v568 = and_r(v527, v567);
																			v569 = any(&v568);
																			if v569 {
																				(v527, v528, v529, v530) = (v568, v532, v539, v558);
																				continue 'l88;
																			} else {
																				break 'b100;
																			}
																		} else {
																			break 'b100;
																		}
																	}
																	'b108: {
																		v561 = cgt_r(v558, splat(1u32 as u32));
																		v562 = v561;
																		v563 = bic_r(v512, v562);
																		v564 = any(&v563);
																		if v564 {
																			v576 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																			v579 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v563, v576), 1);
																			v582 = bsl_r(v563, cne_r(and_r(v579, splat(2u32 as u32)), splat(0u32 as u32)), v561);
																			v585 = v582;
																			break 'b108;
																		} else {
																			v585 = v561;
																			break 'b108;
																		}
																	}
																	v586 = v585;
																	v587 = and_r(v512, v586);
																	v588 = any(&v587);
																	if v588 {
																		v592 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v265 as u32), v322)));
																		v594 = add64(splat64(v23 as u64), cat_w(v592, R([vdupq_n_u32(0); 2])));
																		v595 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v587, v592), 1);
																		{ let i = words2(v592); stj_u32(v587, orr_r(v595, splat(4u32 as u32)), |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	} else {
																		(v518, v519) = (v532, v539);
																		break 'b89;
																	}
																}
															} else {
																(v518, v519) = (v370, v306);
																break 'b89;
															}
														}
														v521 = bsl_r(v373, sub_r(v371, splat(1u32 as u32)), v371);
														v523 = cgt_r(v521, splat(0u32 as u32));
														v524 = and_r(v373, v523);
														v525 = any(&v524);
														if v525 {
															v604 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v275 as u32), mul_r(splat(4u32 as u32), sub_r(v521, splat(1u32 as u32))))));
															v607 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v604), 1);
															v608 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v500), 1);
															v611 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), add_r(splat(v247 as u32), v607)));
															v613 = add64(splat64(v23 as u64), cat_w(v611, R([vdupq_n_u32(0); 2])));
															v614 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v524, v611), 1);
															v616 = clt_r(v608, v614);
															v617 = and_r(v524, v616);
															v618 = any(&v617);
															if v618 {
																v621 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v617, v500), 1);
																{ let i = words2(v611); stj_u32(v617, v621, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															} else {
																(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
																continue 'l70;
															}
														} else {
															(v302, v303, v304, v305, v306) = (v311, v521, v372, v518, v519);
															continue 'l70;
														}
													} else {
														(v302, v303, v304, v305, v306) = (v311, v371, v372, v370, v306);
														continue 'l70;
													}
												} else {
													(v217, v218, v219) = (v304, v305, v306);
													break 'b55;
												}
											} else {
												(v217, v218, v219) = (v304, v305, v306);
												break 'b55;
											}
										}
									} else {
										(v217, v218, v219) = (v199, v200, v201);
										break 'b55;
									}
								}
							}
						}
					}
					if v128 {
						v625 = v198.wrapping_add(1u32);
						if v128 {
							if ((v625 < v22)) {
								(v198, v199, v200, v201) = (v625, v217, v218, v219);
								continue 'l43;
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

/// `merge_passes`'s chunk of every lane.
pub(super) unsafe fn ia0e60220dc455500(cx: Cx) {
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
	if9e0b3c596d4e1a1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `chg_counted`, called.
pub(super) unsafe extern "C" fn ia1332f6b9a4053bf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v38: bool;
	let mut v62: bool;
	let mut v42: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v60: bool;
	let mut v65: bool;
	'b3: {
		v2 = k;
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = 2560u32.wrapping_add(24u32.wrapping_mul(a1));
		v28 = (((v16.wrapping_add(((v24.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (v28 == 0u32);
		if v29 {
			v34 = (((v16.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (v34 > 0u32);
			v38 = v35;
			break 'b3;
		} else {
			v38 = v29;
			break 'b3;
		}
	}
	'b6: {
		if ((!v38)) {
			v62 = false;
			break 'b6;
		} else {
			v42 = 2u32.wrapping_mul(v18);
			v50 = (((v16.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(v42.wrapping_add(v20.wrapping_mul(0u32)).wrapping_add(a1))) as u64))) as u64)) as *const u32).read_unaligned();
			v58 = (((v16.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(v42.wrapping_add(v20.wrapping_mul(6u32)).wrapping_add(v50))) as u64))) as u64)) as *const u32).read_unaligned();
			v60 = (((v58 & 8u32)) == 0u32);
			if v60 {
				v65 = (((v58 & 16u32)) != 0u32);
				v62 = v65;
				break 'b6;
			} else {
				v62 = v60;
				break 'b6;
			}
		}
	}
	return v62;
}

/// `wv_run_key`, called.
pub(super) unsafe extern "C" fn ia18f34e4a591d366(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a3)[first(&v1) & 7] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add64(a0, splat64(176u64 as u64));
			v24 = lda_u64(v23, v1);
			v25 = ib40e2f0d08f5935b(cx, fp.wrapping_add(11776), v1[0], v1[1], v24[0], v24[1], v24[2], v24[3], a2[0], a2[1]);
			(v31, v32, v33) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				v34 = any(&v31);
				if v34 {
					v36 = lda_u64(v23, v31);
					v40 = lda_u32(add64(v36, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v43 = and_r(clt_r(splat(v32 as u32), v40), v33);
					v44 = and_r(v31, v43);
					v45 = any(&v44);
					if v45 {
						'b11: {
							v51 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((v32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v52 = and_r(v44, v51);
							v53 = any(&v52);
							if v53 {
								v56 = { let c0: R<2> = splat(v32 as u32); i8cfc09f404f41556(cx, fp.wrapping_add(11776), v52[0], v52[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
								v61 = { let c0: R<2> = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))) as u32)); ib831cb2839b0f189(cx, fp.wrapping_add(11776), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
								v63 = bsl_r(v52, eq64(v56, v61), v33);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v33;
								break 'b11;
							}
						}
						if v45 {
							v68 = v32.wrapping_add(1u32);
							(v31, v32, v33) = (v44, v68, v66);
							continue 'l3;
						} else {
							v29 = v66;
							break 'b4;
						}
					} else {
						v29 = v33;
						break 'b4;
					}
				} else {
					v29 = v33;
					break 'b4;
				}
			}
		} else {
			v27 = i4585003154077c95(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1], a2[0], a2[1], v16, a4[0], a4[1]);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `wv_counts`, called.
pub(super) unsafe extern "C" fn ia1951c1836ad5e60(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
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
				v35 = ia311daec44ccc4bb(cx, fp.wrapping_add(2560), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4);
				v36 = add64(a2, splat64(324u64 as u64));
				v37 = lda_u32(v36, v1);
				v44 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v37, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v45 = { let c0: R<2> = splat(a4 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(2560), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v44[0], v44[1], c0[0], c0[1]) };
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
					v70 = i40554298c78cedf5(cx, fp.wrapping_add(2560), v67[0], v67[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1]);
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
					v87 = iea4651951698403d(cx, fp.wrapping_add(4096), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], v86[0], v86[1]);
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
			v51 = iea143186463241a3(cx, fp.wrapping_add(0), v1[0], v1[1], v19, v23, v28, a3[0], a3[1], a4);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `wv_xemit`, called.
pub(super) unsafe extern "C" fn ia1f4bd46dfe54d61(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a5)[first(&v1) & 7] as u64);
		v20 = eq64(a5, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a5, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v36 = add_r(a6, a7);
					v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v42 = lda_u32_o(add64(v38, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					i48eb38a36077d764(cx, fp.wrapping_add(11776), v27[0], v27[1], v35[0], v35[1], v35[2], v35[3], a1[0], a1[1], a5[0], a5[1], a5[2], a5[3], v36[0], v36[1], a4[0], a4[1], v42[0], v42[1], a3[0], a3[1]);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v46 = add_r(a7, splat(1u32 as u32));
			v32 = v46;
			break 'b5;
		} else {
			v30 = idf30e65690ece755(cx, fp.wrapping_add(0), v1[0], v1[1], v14, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v18, a6[0], a6[1], a7[0], a7[1]);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_head_clear_items_inner`, called.
pub(super) unsafe extern "C" fn ia22ca794e51f3fed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = if1d0966b391113e2(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `key_len`, called.
pub(super) unsafe extern "C" fn ia24c94215107552e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v12 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
			v25 = v14;
			break 'b3;
		} else {
			v17 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v23 = lda_u32_o(add64(v17, splat64(((64u32.wrapping_add(a1.wrapping_mul(16u32)).wrapping_add(4u32) as u64)) as u64)), v1);
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `po_rel`, called.
pub(super) unsafe extern "C" fn ia2557692da787d1f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v13 = clt_r(a2, splat(64u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u64(add64(a1, splat64(16u64 as u64)), v14);
			v21 = lda_u32(add64(a1, splat64(56u64 as u64)), v14);
			v23 = add_r(add_r(v21, splat(1712u32 as u32)), splat(2200u32 as u32));
			v28 = lda_u64_o(add64(v19, cat_w(add_r(v23, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v14);
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v32 = any(&v15);
		if v32 {
			v34 = lda_u64(a1, v15);
			v35 = add64(a1, splat64(72u64 as u64));
			v36 = i8083503db94b86a9(cx, fp.wrapping_add(11776), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
			v37 = i040fa5c62f5c84cf(cx, fp.wrapping_add(11776), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], v34[0], v34[1], v34[2], v34[3], v35[0], v35[1], v35[2], v35[3], v36[0], v36[1]);
			v38 = bsl_w(v15, v37, v31);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v31;
			break 'b6;
		}
	}
	return v41;
}

/// `px_hash_row`, called.
pub(super) unsafe extern "C" fn ia259dc67d48e88b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = { let c0: R<2> = splat(v18 as u32); i8cfc09f404f41556(cx, fp.wrapping_add(2048), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<2, 4>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<2, 4>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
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
		return eor_r(v43, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	}
}

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn ia26be6a615c75154(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = iaff3dd19e1a7bf07(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = i5c2ed72caaa2a46c(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5[0], v5[1]);
	return v6;
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe extern "C" fn ia2a569b2282d30ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i889cb1842593f916(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encwords_items`'s chunk of every lane.
pub(super) unsafe fn ia2cff0ae41c42c5a(cx: Cx) {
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
	ieb619298ec04ffd9(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `plan_order_order_items`'s chunk of every lane.
pub(super) unsafe fn ia2e7f56503cda5eb(cx: Cx) {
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
	i97f0f1d16f2e0719(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f16_columns`, called.
pub(super) unsafe extern "C" fn ia2e9c19bc1136441(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32_o(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(0), v0[0], v0[1], v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `wv_end_rel`, called.
pub(super) unsafe extern "C" fn ia311daec44ccc4bb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v1 = k;
		v11 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v1);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v38 = { let c0: R<2> = splat(a4 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(2560), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v37[0], v37[1], c0[0], c0[1]) };
			v39 = iea4651951698403d(cx, fp.wrapping_add(2560), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v37[0], v37[1]);
			v41 = ceq_r(v39, splat(0u32 as u32));
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				'b8: {
					v50 = i40554298c78cedf5(cx, fp.wrapping_add(2560), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], v38[0], v38[1]);
					v51 = v50;
					v52 = and_r(v43, v51);
					v53 = bic_r(v43, v51);
					v54 = any(&v52);
					if v54 {
						v60 = lda_u32_o(add64(a0, cat_w(add_r(v38, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v52);
						v62 = add_r(sub_r(v60, splat(1u32 as u32)), splat(0u32 as u32));
						v65 = v62;
						break 'b8;
					} else {
						v65 = splat(v11 as u32);
						break 'b8;
					}
				}
				'b11: {
					v66 = any(&v53);
					if v66 {
						v71 = lda_u32_o(add64(a0, cat_w(add_r(v38, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
						v72 = bsl_r(v53, v71, v65);
						v75 = v72;
						break 'b11;
					} else {
						v75 = v65;
						break 'b11;
					}
				}
				v76 = id283bf94ed8b0df3(cx, fp.wrapping_add(2560), v43[0], v43[1], a1[0], a1[1], a1[2], a1[3], v75[0], v75[1]);
				v77 = bsl_r(v43, v76, splat(4294967295u32 as u32));
				v48 = v77;
				break 'b5;
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = if09828a595568d5e(cx, fp.wrapping_add(0), v1[0], v1[1], v13, v17, v22, a3[0], a3[1], a4);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `enc_run_start`, called.
pub(super) unsafe extern "C" fn ia3145601090791e4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: bool;
	let mut v97: R<2>;
	let mut v125: R<2>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = { let c0: R<2> = sub_r(v30, splat(1u32 as u32)); idad67682b2b21ec5(cx, fp.wrapping_add(15872), v49[0], v49[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = idad67682b2b21ec5(cx, fp.wrapping_add(15872), v102[0], v102[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v88[0], v88[1]);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `wn_vremove`, called.
#[inline]
pub(super) unsafe extern "C" fn ia3178caa477eaa85(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	v2 = k;
	{ let mut b = bits(&v2); if b != 0 { let a = l64(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2])))); let xs = words2(splat(2u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
	{ let mut b = bits(&v2); if b != 0 { let a = l64(add64(add64(a0, splat64(384u64 as u64)), splat64(24u64 as u64))); let xs = words2(splat(4294967295u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	return ;
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn ia35c8a9f7b045f6d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v7: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v18: bool;
	let mut v39: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: bool;
	let mut v82: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v86: bool;
	let mut v89: bool;
	let mut v76: u32;
	'b3: {
		v7 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v18 = (a1 != 4294967295u32);
		if v18 {
			v39 = true;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v39 {
			(v20, v21, v22, v23, v24) = (a1, 0u32, v11, 0u32, v17);
			'l6: loop {
				'b10: {
					v25 = ifb64803d849ff25c(cx, fp.wrapping_add(7680), v7[0], v7[1], a0, v20);
					v27 = (((v25.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v27 == 810440018u32)))) {
						v43 = i00cb61208b9ae335(cx, fp.wrapping_add(7680), v7[0], v7[1], v25);
						v44 = v21.wrapping_add(v43);
						v45 = orr_r(v22, v7);
						(v53, v54, v55, v56) = (v45, v20, v21, v44);
						break 'b10;
					} else {
						'b15: {
							v48 = (((v25.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v50 = (((v25.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v48 < v50)) {
								v62 = v48;
								break 'b15;
							} else {
								v62 = v50;
								break 'b15;
							}
						}
						'b22: {
							v63 = v21.wrapping_add(v62);
							v65 = (((v25.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v66 = (v65 == 809911634u32);
							if v66 {
								v69 = (((v25.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b22;
							} else {
								v73 = v66;
								break 'b22;
							}
						}
						if v73 {
							v76 = (((v25.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v53, v54, v55, v56) = (v22, v76, v63, v24);
							break 'b10;
						} else {
							(v53, v54, v55, v56) = (v22, 4294967295u32, v63, v24);
							break 'b10;
						}
					}
				}
				v57 = bic_r(v7, v53);
				v58 = any(&v57);
				if v58 {
					v79 = v23.wrapping_add(1u32);
					if v58 {
						'b23: {
							v82 = (v54 != 4294967295u32);
							if v82 {
								v86 = if any(&v57) { ((v79 < 65u32)) } else { v82 };
								v89 = v86;
								break 'b23;
							} else {
								v89 = v82;
								break 'b23;
							}
						}
						if v89 {
							(v20, v21, v22, v23, v24) = (v54, v55, v53, v79, v56);
							continue 'l6;
						} else {
							(v31, v32, v33) = (v53, v55, v56);
							break 'b7;
						}
					} else {
						(v31, v32, v33) = (v53, v55, v56);
						break 'b7;
					}
				} else {
					(v31, v32, v33) = (v53, v55, v56);
					break 'b7;
				}
			}
		} else {
			(v31, v32, v33) = (v11, 0u32, v17);
			break 'b7;
		}
	}
	v34 = bic_r(v7, v31);
	return (if any(&v34) { v32 } else { v33 });
}

/// `wv_group_work`, called.
pub(super) unsafe extern "C" fn ia37b0d62fc5c9888(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v56: u64;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	'b3: {
		v0 = k;
		v15 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, a8), 1);
		v16 = cne_r(v15, splat(2u32 as u32));
		v17 = v16;
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i4d3c8505c0814c6f(cx, fp.wrapping_add(19968), v18[0], v18[1], a1, a6, a7[0], a7[1], a8[0], a8[1]);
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
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v28, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v33 = fla((fp as u64).wrapping_add(9472), 4);
			{ let p = ((fp as u64).wrapping_add(9472)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v28.0[r], v.0[r], o)); } }
			v35 = (fp as u64).wrapping_add(9984);
			v36 = (fp as u64).wrapping_add(47616);
			icdb71bb85820b513(cx, fp.wrapping_add(19968), v28[0], v28[1], a0, a1, a2, a3, a4, a5, a6, v35.wrapping_sub(v36));
			v39 = fla((fp as u64).wrapping_add(9984), 296);
			v40 = (l64(v39)[first(&v28) & 7] as u64);
			core::ptr::copy((v40 as u64) as *const u8, (v35 as u64) as *mut u8, 296);
			v42 = { let c0: R<4> = splat64(v35 as u64); if6fe2a0ffc64c8dd(cx, fp.wrapping_add(19968), v28[0], v28[1], c0[0], c0[1], c0[2], c0[3], a7[0], a7[1], a8[0], a8[1], v56, v33[0], v33[1], v33[2], v33[3]) };
			v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v45 = cne_r(v42, splat(4294967295u32 as u32));
			v46 = and_r(v28, v45);
			v47 = bic_r(v28, v45);
			v48 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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

/// `wave_gate_lowest_items`'s chunk of every lane.
pub(super) unsafe fn ia39ef4c9a678fea1(cx: Cx) {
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
	icd42be2efb346c44(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f16_number`, called.
pub(super) unsafe extern "C" fn ia3a354c36a58f412(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }); ia5e558a9d3066d08(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, 0u32, c0[0], c0[1]) };
		v16 = { let c0: R<2> = and_r(a3, splat(1023u32 as u32)); id7b3e245c1b726b4(cx, fp.wrapping_add(4608), v2[0], v2[1], a0, v14[0], v14[1], c0[0], c0[1], 1u32) };
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i499880d26d9933fa(cx, fp.wrapping_add(2560), v26[0], v26[1], a0, a1, a2, 0u32, a3[0], a3[1]);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

