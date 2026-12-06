//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f10ad6cab3eab2c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v15: u32;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v36: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: i64;
	let mut v155: i64;
	let mut v156: i64;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v238: u64;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: u32;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v273: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v32 = idbd3fef0f081d502(cx, fp.wrapping_add(4096), v1, a0, a2);
		if v32 {
			v34 = i21c77cfa6fafc5c8(cx, fp.wrapping_add(4096), v1, a0, a1, a2, a3);
			v40 = v34;
			break 'b3;
		} else {
			'b6: {
				v36 = i2de037c679da3700(cx, fp.wrapping_add(5120), v1, a0, a2);
				if ((((v36 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v45, v46, v47) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v45, v46, v47) = (v1, v6, v15);
					break 'b6;
				}
			}
			v48 = any(&v45);
			if v48 {
				v50 = a0.wrapping_add(8u64);
				v51 = (((v50 as u64)) as *const u64).read_unaligned();
				v52 = a0.wrapping_add(40u64);
				v53 = (((v50 as u64)) as *const u64).read_unaligned();
				v54 = i4cb1fe2ff383ad77(cx, fp.wrapping_add(5120), v45, v51, v52, v53, splat(a2 as u32));
				(v57, v58, v59, v60) = (v45, v54, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v61 = any(&v57);
						if v61 {
							v72 = cne_r(v58, splat(4294967295u32 as u32));
							v73 = and_r(v57, v72);
							v74 = any(&v73);
							if v74 {
								v77 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(5120), v73, a0, v58);
								v82 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v77, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v83 = and_r(v73, v82);
								v85 = ceq_r(v59, splat(0u32 as u32));
								v86 = bic_r(v83, v85);
								v88 = bsl_r(v83, bsl_r(v86, v60, v58), v60);
								v90 = bsl_r(v83, add_r(v59, splat(1u32 as u32)), v59);
								v91 = bic_r(v73, v46);
								v92 = any(&v91);
								if v92 {
									v95 = idf86de7802441dcb(cx, fp.wrapping_add(4096), v91, a0, a2, v58);
									(v57, v58, v59, v60) = (v91, v95, v90, v88);
									continue 'l9;
								} else {
									(v63, v64) = (v90, v88);
									break 'b14;
								}
							} else {
								(v63, v64) = (v59, v60);
								break 'b14;
							}
						} else {
							(v63, v64) = (v59, v60);
							break 'b14;
						}
					}
					'b19: {
						v65 = bic_r(v45, v46);
						v67 = cne_r(v63, splat(1u32 as u32));
						v68 = and_r(v65, v67);
						v69 = any(&v68);
						if v69 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v99 = bsl_r(v68, splat(5u32 as u32), splat(v47 as u32));
							v100 = orr_r(v46, v68);
							(v103, v104) = (v100, v99);
							break 'b19;
						} else {
							(v103, v104) = (v46, splat(v47 as u32));
							break 'b19;
						}
					}
					v105 = bic_r(v65, v103);
					v106 = any(&v105);
					if v106 {
						'b24: {
							v108 = ibad9eb483268a6cc(cx, fp.wrapping_add(4096), v105, a0, v64, 29u32);
							v110 = cne_r(v108, splat(4294967295u32 as u32));
							v111 = and_r(v105, v110);
							v112 = any(&v111);
							if v112 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v64)[last(&v111)] as u32));
								v116 = bsl_r(v111, splat(6u32 as u32), v104);
								v117 = orr_r(v103, v111);
								(v120, v121) = (v117, v116);
								break 'b24;
							} else {
								(v120, v121) = (v103, v104);
								break 'b24;
							}
						}
						v122 = bic_r(v105, v120);
						v123 = any(&v122);
						if v123 {
							'b29: {
								v125 = i5729e87b1d28e8b7(cx, fp.wrapping_add(4096), v122, a0, a2, 28u32);
								v127 = cne_r(v125, splat(4294967295u32 as u32));
								v128 = and_r(v122, v127);
								v129 = any(&v128);
								if v129 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v133 = bsl_r(v128, splat(7u32 as u32), v121);
									v134 = orr_r(v120, v128);
									(v137, v138) = (v134, v133);
									break 'b29;
								} else {
									(v137, v138) = (v120, v121);
									break 'b29;
								}
							}
							v139 = bic_r(v122, v137);
							v140 = any(&v139);
							if v140 {
								v142 = (fp as u64).wrapping_add(1792);
								v143 = i5ae70b7fc93bf160(cx, fp.wrapping_add(4096), v139, splat64(a0 as u64), v64, v142, splat64(a3 as u64));
								v145 = cne_r(v143, splat(4294967295u32 as u32));
								v146 = and_r(v139, v145);
								v147 = bsl_r(v146, v143, v138);
								v148 = orr_r(v137, v146);
								v149 = bic_r(v139, v148);
								v150 = any(&v149);
								if v150 {
									'b36: {
										v154 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
										v155 = (a2 as i64);
										v156 = (((v142 as u64)) as *const i64).read_unaligned();
										i1d4bcc78e89bd9b1(cx, fp.wrapping_add(4096), v149, a1, 0u32, splat64(v154 as u64), splat64(v155 as u64), splat64(v156 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v158 = ibad9eb483268a6cc(cx, fp.wrapping_add(4096), v149, a0, v64, 30u32);
										v160 = cne_r(v158, splat(4294967295u32 as u32));
										v161 = and_r(v149, v160);
										v162 = any(&v161);
										if v162 {
											v165 = i75dc5679844c03f1(cx, fp.wrapping_add(4096), v161, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v158, a3);
											v167 = cne_r(v165, splat(4294967295u32 as u32));
											v168 = and_r(v161, v167);
											v169 = bsl_r(v168, v165, v147);
											v170 = orr_r(v148, v168);
											(v173, v174) = (v170, v169);
											break 'b36;
										} else {
											(v173, v174) = (v148, v147);
											break 'b36;
										}
									}
									v175 = bic_r(v149, v173);
									v176 = any(&v175);
									if v176 {
										v178 = i5729e87b1d28e8b7(cx, fp.wrapping_add(4096), v175, a0, a2, 27u32);
										v180 = ceq_r(v178, splat(4294967295u32 as u32));
										v181 = and_r(v175, v180);
										v182 = bsl_r(v181, splat(4294967295u32 as u32), v174);
										v183 = orr_r(v173, v181);
										v184 = bic_r(v175, v183);
										v185 = any(&v184);
										if v185 {
											'b43: {
												v188 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(5120), v184, a0, v178);
												v191 = cne_r(and_r(v188, splat(65535u32 as u32)), splat(23u32 as u32));
												v192 = and_r(v184, v191);
												v193 = any(&v192);
												if v193 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v178)[last(&v192)] as u32));
													v197 = bsl_r(v192, splat(8u32 as u32), v182);
													v198 = orr_r(v183, v192);
													(v201, v202) = (v198, v197);
													break 'b43;
												} else {
													(v201, v202) = (v183, v182);
													break 'b43;
												}
											}
											v203 = bic_r(v184, v201);
											v204 = any(&v203);
											if v204 {
												v206 = (((v50 as u64)) as *const u64).read_unaligned();
												v207 = (((v50 as u64)) as *const u64).read_unaligned();
												v208 = i4cb1fe2ff383ad77(cx, fp.wrapping_add(5120), v203, v206, v52, v207, v178);
												(v211, v212, v213, v214, v215) = (v203, v208, v201, splat((0i64 as i32) as u32), v202);
												'l46: loop {
													'b51: {
														v216 = any(&v211);
														if v216 {
															v224 = cne_r(v212, splat(4294967295u32 as u32));
															v225 = and_r(v211, v224);
															v226 = any(&v225);
															if v226 {
																'b56: {
																	v229 = id5604f6bd2d4bc7d(cx, fp.wrapping_add(4096), v225, a0, v212);
																	v231 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
																	v232 = and_r(v225, v231);
																	v233 = bic_r(v225, v232);
																	v234 = bic_r(v233, v213);
																	v235 = any(&v234);
																	if v235 {
																		v238 = (fp as u64).wrapping_add(3072);
																		v239 = iee4f2a3467b98f48(cx, fp.wrapping_add(4096), v234, a0, a1, splat(a2 as u32), v214, splat((-1i64 as i32) as u32), v212, v238, a3);
																		v241 = cne_r(v239, splat(4294967295u32 as u32));
																		v242 = and_r(v234, v241);
																		v243 = bsl_r(v242, v239, v215);
																		v244 = orr_r(v213, v242);
																		v245 = bic_r(v234, v244);
																		v246 = any(&v245);
																		if v246 {
																			'b61: {
																				v255 = (((v238 as u64)) as *const u32).read_unaligned();
																				if ((v255 != 4294967295u32)) {
																					v259 = (((v238 as u64)) as *const u32).read_unaligned();
																					v260 = ia2b1e6759e495478(cx, fp.wrapping_add(4096), v245, a0, a1, splat(a2 as u32), v214, splat(v259 as u32), a3);
																					v262 = cne_r(v260, splat(4294967295u32 as u32));
																					v263 = and_r(v245, v262);
																					v264 = bsl_r(v263, v260, v243);
																					v265 = orr_r(v244, v263);
																					v266 = bic_r(v245, v265);
																					(v269, v270, v271) = (v266, v265, v264);
																					break 'b61;
																				} else {
																					(v269, v270, v271) = (v245, v244, v243);
																					break 'b61;
																				}
																			}
																			v273 = bsl_r(v269, add_r(v214, splat((1i64 as i32) as u32)), v214);
																			(v249, v250, v251) = (v270, v273, v271);
																			break 'b56;
																		} else {
																			(v249, v250, v251) = (v244, v214, v243);
																			break 'b56;
																		}
																	} else {
																		(v249, v250, v251) = (v213, v214, v215);
																		break 'b56;
																	}
																}
																v252 = bic_r(v225, v249);
																v253 = any(&v252);
																if v253 {
																	v275 = ib1d5bd025e17227a(cx, fp.wrapping_add(4096), v252, a0, v178, v212);
																	(v211, v212, v213, v214, v215) = (v252, v275, v249, v250, v251);
																	continue 'l46;
																} else {
																	(v218, v219) = (v249, v251);
																	break 'b51;
																}
															} else {
																(v218, v219) = (v213, v215);
																break 'b51;
															}
														} else {
															(v218, v219) = (v213, v215);
															break 'b51;
														}
													}
													v220 = bic_r(v203, v218);
													v221 = bsl_r(v220, splat(4294967295u32 as u32), v219);
													v40 = v221;
													break 'b3;
												}
											} else {
												v40 = v202;
												break 'b3;
											}
										} else {
											v40 = v182;
											break 'b3;
										}
									} else {
										v40 = v174;
										break 'b3;
									}
								} else {
									v40 = v147;
									break 'b3;
								}
							} else {
								v40 = v138;
								break 'b3;
							}
						} else {
							v40 = v121;
							break 'b3;
						}
					} else {
						v40 = v104;
						break 'b3;
					}
				}
			} else {
				v40 = splat(v47 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `span_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f1fbdff4a0ad4cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f43c86abb87005f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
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

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2f4bdc4b1967829f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v5 = ib54ae522ae7984a1(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			i841100fc9a10d192(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i733d4817de050a86(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2fbb0bc42e9d9057(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v25: R<2>;
	let mut v40: u32;
	let mut v42: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: bool;
	let mut v81: u64;
	let mut v87: u8;
	let mut v92: u64;
	let mut v97: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: bool;
	let mut v148: bool;
	let mut v151: bool;
	let mut v155: u64;
	let mut v159: u64;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v143: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v215: u32;
	let mut v211: u64;
	v25 = k;
	v40 = ifb40ccd3851ed5d8(cx, fp.wrapping_add(2560), v25, a0, a1);
	v42 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v40);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v52 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v54, v55) = (0u32, v52);
	'l1: loop {
		'b4: {
			v59 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
			v60 = (v54 < v42);
			if v60 {
				v81 = v55;
				break 'b4;
			} else {
				v81 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v59 as u64)) as *mut u64).write_unaligned(v81);
			if v60 {
				'b10: {
					v87 = (((a0.wrapping_add(((376u32.wrapping_add(v54) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v87 as u32)) == 1u32)) {
						v97 = 8u32;
						break 'b10;
					} else {
						v97 = 4u32;
						break 'b10;
					}
				}
				v98 = (v97 as u64);
				v104 = v55.wrapping_add(v98.wrapping_mul(((v40 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v92 = v104;
				break 'b9;
			} else {
				v92 = v55;
				break 'b9;
			}
		}
		'b15: {
			v93 = any(&v25);
			if v93 {
				v106 = v54.wrapping_add(1u32);
				if v93 {
					if ((v106 < 16u32)) {
						(v54, v55) = (v106, v92);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v92);
			v64 = (v40 as u64);
			v65 = 4u64.wrapping_mul(v64);
			v69 = v92.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v69);
			v75 = v69.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v76 = 2u64.wrapping_mul(v64);
			if ((16u64 < v76)) {
				v114 = 16u64;
				'l20: loop {
					v115 = v114.wrapping_mul(2u64);
					if v93 {
						if ((v115 < v76)) {
							v114 = v115;
							continue 'l20;
						} else {
							v117 = v115;
							break 'b21;
						}
					} else {
						v117 = v115;
						break 'b21;
					}
				}
			} else {
				v117 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v75);
		v120 = 4u64.wrapping_mul(v117);
		v124 = v75.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v124);
		v130 = v124.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v139, v140) = (0u32, v130);
		'l24: loop {
			'b29: {
				v141 = (v139 < v42);
				if v141 {
					v148 = i67520c59e280edd0(cx, fp.wrapping_add(2560), v25, a0, v139);
					v151 = v148;
					break 'b29;
				} else {
					v151 = v141;
					break 'b29;
				}
			}
			'b32: {
				v155 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v139)) as u64)));
				if v151 {
					v159 = v140;
					break 'b32;
				} else {
					v159 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v155 as u64)) as *mut u64).write_unaligned(v159);
				if v151 {
					v169 = v140.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v172 = v169;
					break 'b35;
				} else {
					v172 = v140;
					break 'b35;
				}
			}
			'b40: {
				if v93 {
					v174 = v139.wrapping_add(1u32);
					if v93 {
						if ((v174 < 16u32)) {
							(v139, v140) = (v174, v172);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v143 = a0.wrapping_add(632u64);
			(((v143 as u64)) as *mut u32).write_unaligned(((v117.wrapping_sub(1u64) as u32)));
			v182 = 0u32;
			'l43: loop {
				'b48: {
					v184 = 776u32.wrapping_add(16u32.wrapping_mul(v182));
					(((a0.wrapping_add(((v184 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v184.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v93 {
						v215 = v182.wrapping_add(1u32);
						if v93 {
							if ((v215 < 16u32)) {
								v182 = v215;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1032u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1036u64) as u64)) as *mut u32).write_unaligned(0u32);
				v211 = a0.wrapping_add(320u64);
				(((v211 as u64)) as *mut u64).write_unaligned(v172.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `refs_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i302ff39e78bcf03d(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v102 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v97, v48, v101);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(0u64), 30u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i308121e5be784092(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v120: u32;
	let mut v121: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v140: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v137: R<2>;
	let mut v158: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v407: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: R<4>;
	let mut v436: u64;
	let mut v203: u64;
	let mut v207: R<2>;
	let mut v419: u64;
	let mut v421: R<2>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v225: u32;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v214: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v226: R<4>;
	let mut v228: u64;
	let mut v434: u64;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v435: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v439: u64;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v438: u64;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v442: u64;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v441: u64;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v292: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(27648), v14);
	v74 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v74 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	core::ptr::copy((v72 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v77 = ia215259217eebe44(cx, fp.wrapping_add(27648), v14, a29);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v81 = i6506bd37c82c5674(cx, fp.wrapping_add(27648), v14, v77);
			v85 = a1.wrapping_add((((v77.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v88 = a2.wrapping_add(((v77.wrapping_mul(v69) as u64)));
			v94 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v95 = a4.wrapping_add(v94);
			v96 = a5.wrapping_add(v94);
			v97 = a29.wrapping_sub(v81);
			v99 = ceq_r(a30, splat(0u32 as u32));
			v100 = and_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v103 = a27.wrapping_add(0u64);
					v108 = (((v95.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = (v97 >= v108);
					if v109 {
						v123 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v120 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v121 = (v120 != 0u32);
							if v121 {
								v136 = splat(if v121 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v132 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v134 = bsl_r(v100, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
								v136 = v134;
								break 'b13;
							}
						}
						v137 = bsl_r(v100, v136, splat(if v109 { u32::MAX } else { 0 }));
						v123 = v137;
						break 'b8;
					}
				}
				v124 = v123;
				v125 = bic_r(v100, v124);
				v127 = (words2(bsl_r(v125, splat(0u32 as u32), splat(1u32 as u32)))[first(&v100) & 7] as u32);
				(((v103 as u64)) as *mut u32).write_unaligned(v127);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v114 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v115 = (v114 != 0u32);
		if v115 {
			return ;
		} else {
			'b16: {
				v140 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v88 as u64) as *const u8, (v140 as u64) as *mut u8, 24);
				v143 = (((v85.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v14, v71, v143);
				v146 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v14, v71, v146);
				v148 = (((v140 as u64)) as *const u64).read_unaligned();
				v149 = (v148 as u32);
				v151 = (((v144.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v153 = (((v144.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v151 < v153)) {
					v158 = v151;
					break 'b16;
				} else {
					v158 = v153;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v158)) {
					(v161, v162, v163, v164) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v165 = add_r(splat(v161 as u32), a30);
							v166 = clt_r(v165, splat(v158 as u32));
							v167 = v166;
							v168 = and_r(v14, v167);
							v169 = any(&v168);
							if v169 {
								v184 = (((v144.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v185 = mul_r(splat(4u32 as u32), v165);
								v190 = ld_u32((0u64.wrapping_add((v184 as u64)).wrapping_add((v144 as u64))) as *const u8, ix_on(v168, v185), 1);
								v192 = bsl_r(v168, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v190.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v166);
								v195 = v192;
								break 'b25;
							} else {
								v195 = v166;
								break 'b25;
							}
						}
						'b33: {
							v196 = v195;
							v197 = and_r(v14, v196);
							v198 = any(&v197);
							if v198 {
								'b35: {
									v200 = (fp as u64).wrapping_add(21004);
									v201 = (((v200 as u64)) as *const u32).read_unaligned();
									v202 = fla((fp as u64).wrapping_add(24064), 4);
									v436 = (fp as u64).wrapping_add(24064);
									v203 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((fp as u64).wrapping_add(34560), 4);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v434 = v228.wrapping_shl(5u64 as u32);
											v229 = add64(v226, splat64(v434 as u64));
											v231 = i16ac204cdd657e7e(cx, fp.wrapping_add(36352), v197, v144, v165, v201.wrapping_add(v225));
											{ let v: R<4> = v231; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v434 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v198 {
												v244 = v225.wrapping_add(1u32);
												if v198 {
													if ((v244 < 4u32)) {
														v225 = v244;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v234 = fla((fp as u64).wrapping_add(34560), 4);
									v435 = (fp as u64).wrapping_add(34560);
									v235 = i5b830a552ba5b092(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v436);
									v236 = bsl_r(v197, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((fp as u64).wrapping_add(24576), 4);
									v439 = (fp as u64).wrapping_add(24576);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v438 = v254.wrapping_shl(5u64 as u32);
											v255 = add64(v234, splat64(v438 as u64));
											v257 = i16ac204cdd657e7e(cx, fp.wrapping_add(36352), v197, v144, v165, v238.wrapping_add(v252));
											{ let v: R<4> = v257; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v438 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v198 {
												v270 = v252.wrapping_add(1u32);
												if v198 {
													if ((v270 < 4u32)) {
														v252 = v270;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v260 = i5b830a552ba5b092(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v439);
									v262 = bsl_r(v197, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((fp as u64).wrapping_add(25088), 4);
									v442 = (fp as u64).wrapping_add(25088);
									core::ptr::copy((v71 as u64) as *const u8, (v203 as u64) as *mut u8, 176);
									if v198 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v441 = v280.wrapping_shl(5u64 as u32);
											v281 = add64(v234, splat64(v441 as u64));
											v283 = i16ac204cdd657e7e(cx, fp.wrapping_add(36352), v197, v144, v165, v264.wrapping_add(v278));
											{ let v: R<4> = v283; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v197, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v441 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v198 {
												v292 = v278.wrapping_add(1u32);
												if v198 {
													if ((v292 < 4u32)) {
														v278 = v292;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v286 = i5b830a552ba5b092(cx, fp.wrapping_add(36352), v197, splat64(v203 as u64), splat(v149 as u32), v435, v442);
								v288 = bsl_r(v197, and_r(v286, v262), splat(if false { u32::MAX } else { 0 }));
								v207 = v288;
								break 'b33;
							} else {
								v207 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v208 = fla((fp as u64).wrapping_add(26112), 8);
							v209 = v207;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = fla((fp as u64).wrapping_add(26368), 8);
							i1f91447c56ef8ac8(cx, fp.wrapping_add(27648), v14, v211, a30, a31, a27);
							v214 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(26368), &v14, 8);
							v219 = and_r(v195, ceq_r(v207, R([vdupq_n_u32(0); 2])));
							v220 = bic_r(v14, v219);
							v222 = ide1fcc83f1618589(cx, fp.wrapping_add(27648), v14, bsl_r(v220, splat(4294967295u32 as u32), v165), a30, a31, a27);
							if ((v222 < v162)) {
								v302 = v222;
								break 'b42;
							} else {
								v302 = v162;
								break 'b42;
							}
						}
						'b55: {
							v303 = and_r(v14, v209);
							v304 = any(&v303);
							if v304 {
								v306 = fla((fp as u64).wrapping_add(25344), 4);
								v307 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(4 * r))));
								v308 = R(core::array::from_fn(|r| vshlq_u32(v307.0[r], vdupq_n_s32(-3))));
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = iff7f0a316d72f3c0(cx, fp.wrapping_add(27648), v14, bsl_r(v210, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v163.wrapping_add(v313);
							if v304 {
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v164, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v147 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = i16ac204cdd657e7e(cx, fp.wrapping_add(27648), v303, v144, v165, v325);
								{ let i = words2(v321); stj_u64(v303, v326, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v147 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((fp as u64).wrapping_add(24064), 4);
								v335 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v331); stj_u64(v303, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v147 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((fp as u64).wrapping_add(24576), 4);
								v344 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v340); stj_u64(v303, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v147 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(25088), 4);
								v353 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v349); stj_u64(v303, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v147 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24192), 4);
								v362 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v358); stj_u64(v303, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v147 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(24320), 4);
								v371 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v367); stj_u64(v303, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v147 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24704), 4);
								v380 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v376); stj_u64(v303, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v147 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24832), 4);
								v389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let i = words2(v385); stj_u64(v303, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v164, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v161.wrapping_add(a31);
							if v397 {
								if ((v399 < v158)) {
									(v161, v162, v163, v164) = (v399, v302, v314, v396);
									continue 'l19;
								} else {
									(v171, v172, v173) = (v302, v396, v314);
									break 'b20;
								}
							} else {
								(v171, v172, v173) = (v302, v396, v314);
								break 'b20;
							}
						} else {
							(v171, v172, v173) = (v302, v396, v314);
							break 'b20;
						}
					}
				} else {
					(v171, v172, v173) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v176 = cne_r(a30, splat(0u32 as u32));
			v177 = and_r(v14, v176);
			v178 = bic_r(v14, v177);
			v179 = any(&v178);
			if v179 {
				'b30: {
					v407 = v147.wrapping_add(336u64);
					if ((v171 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i2b0e86c58884f0fd(cx, fp.wrapping_add(27648), v178, v144, v171, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v147.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v172));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v424 = v147.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v172, R([vdupq_n_u32(0); 2])))[last(&v178)] as u64));
				v427 = v147.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v173 as u64)));
				(((v96.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v178)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i309648a80bccf1d6(cx: Cx) {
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
	i6e3a9af99d830be6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i309d9bf7e04aeaa5(cx: Cx) {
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
	i9975f6fbb5ebf2f5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `one_level`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i30fabf7a26443d27(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v68: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v63: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v206: bool;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v208: R<2>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v259: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v256: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v18 = add64(a0, splat64(184u64 as u64));
	v19 = lda_u64(v18, v3);
	v21 = lda_u32_o(add64(v19, splat64(0u64 as u64)), v3);
	v22 = sub_r(v21, splat(1u32 as u32));
	v23 = lda_u64(a1, v3);
	v24 = add64(a1, splat64(36u64 as u64));
	v25 = lda_u32(v24, v3);
	v30 = lda_u32_o(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(a2, splat(1u32 as u32));
	v32 = lda_u64(v18, v3);
	v33 = i3abd0f8db9b358de(cx, fp.wrapping_add(36352), v3, v32, v22);
	(v35, v36) = (v3, a2);
	'l1: loop {
		'b6: {
			v37 = any(&v35);
			if v37 {
				'b7: {
					v39 = cgt_r(v36, splat(0u32 as u32));
					v40 = v39;
					v41 = and_r(v35, v40);
					v42 = any(&v41);
					if v42 {
						v45 = lda_u64(a1, v41);
						v46 = lda_u32(v24, v41);
						v52 = lda_u32(add64(v45, cat_w(add_r(v46, mul_r(splat(4u32 as u32), sub_r(v36, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v41);
						v53 = iafd64070f1d53ae4(cx, fp.wrapping_add(36352), v41, a0, v33, v22, v52, v30);
						v54 = bsl_r(v41, v53, v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				v58 = v57;
				v59 = and_r(v35, v58);
				v60 = any(&v59);
				if v60 {
					v63 = bsl_r(v59, sub_r(v36, splat(1u32 as u32)), v36);
					(v35, v36) = (v59, v63);
					continue 'l1;
				} else {
					(v66, v67) = (v3, v31);
					break 'b6;
				}
			} else {
				(v66, v67) = (v3, v31);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v68 = any(&v66);
				if v68 {
					'b15: {
						v70 = lda_u64(a1, v66);
						v72 = lda_u32(add64(v70, splat64(0u64 as u64)), v66);
						v73 = clt_r(v67, v72);
						v74 = v73;
						v75 = and_r(v66, v74);
						v76 = any(&v75);
						if v76 {
							v79 = lda_u64(a1, v75);
							v80 = lda_u32(v24, v75);
							v85 = lda_u32(add64(v79, cat_w(add_r(v80, mul_r(splat(4u32 as u32), v67)), R([vdupq_n_u32(0); 2]))), v75);
							v86 = iafd64070f1d53ae4(cx, fp.wrapping_add(36352), v75, a0, v33, v22, v85, v30);
							v87 = bsl_r(v75, v86, v73);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v73;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v66, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v67, splat(1u32 as u32)), v67);
						(v66, v67) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v36, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v36, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v67);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v119 = lda_u64(a1, v118);
							v121 = lda_u32(add64(a1, splat64(40u64 as u64)), v118);
							v126 = lda_u32(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 2]))), v118);
							v129 = and_r(v116, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v112, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v101);
							v132 = orr_r(v102, v130);
							v133 = bic_r(v112, v132);
							v134 = any(&v133);
							if v134 {
								v137 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v133, v137, v131, v132);
								continue 'l14;
							} else {
								(v105, v106) = (v132, v131);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b29: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						'b30: {
							v140 = fla((fp as u64).wrapping_add(10496), 376);
							v141 = add64(a0, splat64(208u64 as u64));
							v142 = lda_u32(v141, v107);
							v144 = lda_u64(add64(a0, splat64(176u64 as u64)), v107);
							v145 = fla((fp as u64).wrapping_add(43264), 376);
							v146 = fla((fp as u64).wrapping_add(55296), 376);
							v147 = (l64(a0)[first(&v107) & 7] as u64);
							v149 = eq64(a0, splat64(v147 as u64));
							v150 = bic_r(v107, v149);
							v151 = any(&v150);
							if v151 {
								ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(79872), v107, a0, v142);
								v157 = fla((fp as u64).wrapping_add(97792), 376);
								cpyb((fp as u64).wrapping_add(55296), (fp as u64).wrapping_add(97792), &v107, 376);
								break 'b30;
							} else {
								i7888dccf5d0f6cd9(cx, fp.wrapping_add(79872), v107, v147, v142);
								v161 = fla((fp as u64).wrapping_add(97792), 376);
								cpyb((fp as u64).wrapping_add(55296), (fp as u64).wrapping_add(97792), &v107, 376);
								break 'b30;
							}
						}
						cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v107, 376);
						v165 = fla((fp as u64).wrapping_add(43568), 376);
						stj_u32(v107, v22, |j| (((fp as u64).wrapping_add(43568)).wrapping_add(j as u64 * 376)) as *mut u8);
						v167 = fla((fp as u64).wrapping_add(43440), 376);
						stj_u64(v107, v144, |j| (((fp as u64).wrapping_add(43440)).wrapping_add(j as u64 * 376)) as *mut u8);
						v169 = fla((fp as u64).wrapping_add(43560), 376);
						stj_u32(v107, v30, |j| (((fp as u64).wrapping_add(43560)).wrapping_add(j as u64 * 376)) as *mut u8);
						v171 = fla((fp as u64).wrapping_add(43544), 376);
						stj_u64(v107, v33, |j| (((fp as u64).wrapping_add(43544)).wrapping_add(j as u64 * 376)) as *mut u8);
						v173 = fla((fp as u64).wrapping_add(43552), 376);
						stj_u64(v107, v33, |j| (((fp as u64).wrapping_add(43552)).wrapping_add(j as u64 * 376)) as *mut u8);
						v175 = fla((fp as u64).wrapping_add(67584), 376);
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(43264), &v107, 376);
						v177 = fla((fp as u64).wrapping_add(22528), 376);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(67584), &v107, 376);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(22528), &v107, 376);
						v180 = ie992af5b148089a0(cx, fp.wrapping_add(36352), v107, v140);
						(v182, v183, v184, v185) = (v107, v180, v105, v106);
						'l31: loop {
							'b36: {
								v186 = any(&v182);
								if v186 {
									v194 = cne_r(v183, splat(4294967295u32 as u32));
									v195 = and_r(v182, v194);
									v196 = any(&v195);
									if v196 {
										v199 = lda_u32(v141, v195);
										v200 = if4d246773a9775bb(cx, fp.wrapping_add(36352), v195, a0, v199, v183, v22);
										(v203, v204, v205) = (v195, v36, splat(if false { u32::MAX } else { 0 }));
										'l37: loop {
											'b42: {
												v206 = any(&v203);
												if v206 {
													v218 = clt_r(v204, v67);
													v221 = and_r(v218, ceq_r(v205, R([vdupq_n_u32(0); 2])));
													v222 = and_r(v203, v221);
													v223 = any(&v222);
													if v223 {
														'b47: {
															v226 = lda_u64(a1, v222);
															v228 = lda_u32(add64(a1, splat64(40u64 as u64)), v222);
															v229 = mul_r(splat(4u32 as u32), v204);
															v233 = lda_u32(add64(v226, cat_w(add_r(v228, v229), R([vdupq_n_u32(0); 2]))), v222);
															v234 = cne_r(v233, splat(1u32 as u32));
															v235 = v234;
															v236 = and_r(v222, v235);
															v237 = any(&v236);
															if v237 {
																v240 = lda_u64(a1, v236);
																v241 = lda_u32(v24, v236);
																v245 = lda_u32(add64(v240, cat_w(add_r(v241, v229), R([vdupq_n_u32(0); 2]))), v236);
																v246 = ief7d374970b94240(cx, fp.wrapping_add(36352), v236, a0, v245, v22);
																v248 = bsl_r(v236, eq64(v246, v200), v234);
																v251 = v248;
																break 'b47;
															} else {
																v251 = v234;
																break 'b47;
															}
														}
														v252 = bsl_r(v222, v251, v205);
														v253 = bic_r(v222, v184);
														v254 = any(&v253);
														if v254 {
															v256 = add_r(v204, splat(1u32 as u32));
															(v203, v204, v205) = (v253, v256, v252);
															continue 'l37;
														} else {
															v208 = v252;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												} else {
													v208 = v205;
													break 'b42;
												}
											}
											v209 = bic_r(v195, v184);
											v211 = ceq_r(v208, R([vdupq_n_u32(0); 2]));
											v212 = and_r(v209, v211);
											v213 = bsl_r(v212, splat(if false { u32::MAX } else { 0 }), v185);
											v214 = orr_r(v184, v212);
											v215 = bic_r(v195, v214);
											v216 = any(&v215);
											if v216 {
												v259 = ie992af5b148089a0(cx, fp.wrapping_add(36352), v215, v140);
												(v182, v183, v184, v185) = (v215, v259, v214, v213);
												continue 'l31;
											} else {
												(v188, v189) = (v214, v213);
												break 'b36;
											}
										}
									} else {
										(v188, v189) = (v184, v185);
										break 'b36;
									}
								} else {
									(v188, v189) = (v184, v185);
									break 'b36;
								}
							}
							v190 = bic_r(v107, v188);
							v191 = bsl_r(v190, splat(if true { u32::MAX } else { 0 }), v189);
							v154 = v191;
							break 'b29;
						}
					} else {
						v154 = v106;
						break 'b29;
					}
				}
				return v154;
			}
		}
	}
}

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3113508f8b08e504(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v44: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla((fp as u64).wrapping_add(2048), 4);
		v44 = (fp as u64).wrapping_add(2048);
		v14 = i756945dd2f7da244(cx, fp.wrapping_add(3072), v0, a0, a6, v44, a7);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = sx64(a4);
				v26 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
				ic07c47925b067537(cx, fp.wrapping_add(3072), v18, a1, 1u32, v22, v23, v24, v25, a5, v26);
				v28 = ib6a52e87ef05766f(cx, fp.wrapping_add(3072), v18, a0, a6, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i586075f6a683feaa(cx, fp.wrapping_add(3072), v31, a0, a1, a2, a3, a4, v28, a7);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3115456d950a1584(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: u32;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v447: u32;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v363: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v317: u32;
	let mut v320: R<4>;
	let mut v371: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u64;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v497: R<2>;
	let mut v503: R<2>;
	let mut v509: R<2>;
	let mut v515: R<2>;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v523: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v408: R<2>;
	let mut v409: u32;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v535: R<4>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v373: R<2>;
	let mut v375: u32;
	let mut v377: R<4>;
	let mut v382: R<4>;
	let mut v383: i32;
	let mut v387: R<2>;
	let mut v410: bool;
	let mut v406: R<2>;
	let mut v544: R<2>;
	let mut v546: R<4>;
	let mut v551: R<2>;
	let mut v557: R<2>;
	let mut v574: R<2>;
	let mut v578: R<2>;
	let mut v579: R<4>;
	let mut v582: R<2>;
	let mut v583: u32;
	let mut v401: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v562: u32;
	let mut v563: u64;
	let mut v564: R<4>;
	let mut v566: R<2>;
	let mut v584: bool;
	let mut v430: R<4>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v572: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v436: u32;
	let mut v596: R<4>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v602: u32;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v617: R<2>;
	let mut v619: R<4>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v631: u32;
	let mut v632: u64;
	let mut v633: R<4>;
	let mut v634: u64;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v657: u32;
	let mut v658: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v662: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(33280), v14);
	v81 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = ia215259217eebe44(cx, fp.wrapping_add(33280), v14, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = i6506bd37c82c5674(cx, fp.wrapping_add(33280), v14, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v14, v125);
			v127 = bic_r(v14, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v127, v78, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v127, v78, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v127, v78, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v127, v78, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v127, v78, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v127, v78, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					v166 = (((v95 as u64)) as *const u32).read_unaligned();
					v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = i3cd59e71b085cfa5(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166);
					v170 = ifa849d96f136b07f(cx, fp.wrapping_add(33280), v162, v132, v141, v144, v118, v166, v168);
					v171 = cne_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v171, cne_r(v170, splat(4294967294u32 as u32)));
					v175 = and_r(v173, cne_r(v170, splat(4294967293u32 as u32)));
					v179 = ceq_r(and_r(v175, cne_r(v170, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v180 = and_r(v162, v179);
					v181 = orr_r(v161, v180);
					v182 = bic_r(v162, v181);
					v183 = any(&v182);
					if v183 {
						'b18: {
							v186 = (((v148 as u64)) as *const u32).read_unaligned();
							v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), v118), splat(0u32 as u32))));
							v193 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v182, v190), 1);
							v194 = i15e3c223888abed2(cx, fp.wrapping_add(33280), v182, v132, v193, v166);
							v195 = and_r(v156, splat(268435455u32 as u32));
							v196 = add_r(v194, splat(8u32 as u32));
							v199 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v182, v196), 1);
							v200 = (fp as u64).wrapping_add(23552);
							v201 = v92.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v182, v78, v202);
							v204 = v92.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v182, v78, v205);
							v208 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v209 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v182, v78, v208);
							v210 = (fp as u64).wrapping_add(25344);
							i2eaf1d84988a9335(cx, fp.wrapping_add(33280), v182, v92, v203, v206, 5u32, v168, 2u32, v209);
							v212 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v212 as u64) as *const u8, (v210 as u64) as *mut u8, 56);
							core::ptr::copy((v210 as u64) as *const u8, (v200 as u64) as *mut u8, 56);
							v216 = (((v210.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v218 = add_r(splat(v168.wrapping_mul(8u32) as u32), v170);
							v220 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
							v226 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v182, v223), 1);
							v227 = cne_r(v226, splat(0u32 as u32));
							v228 = i65cee6ed981b08a2(cx, fp.wrapping_add(33280), v182, v132, v141, v144, v118, v166);
							v230 = cne_r(v228, splat(4294967295u32 as u32));
							v231 = and_r(v182, v230);
							v232 = any(&v231);
							if v232 {
								v235 = iff99026ff466cb8e(cx, fp.wrapping_add(33280), v231, splat64(v78 as u64), v132, v135, v138, v141, v200, v144, v147, v118, v166, v168);
								v237 = ceq_r(v235, splat(4294967295u32 as u32));
								v238 = and_r(v231, v237);
								v239 = orr_r(v181, v238);
								v240 = bic_r(v231, v239);
								v241 = any(&v240);
								if v241 {
									'b24: {
										v248 = mul_r(splat(4u32 as u32), v235);
										v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
										v254 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v251), 1);
										v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
										v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
										v261 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v258), 1);
										v264 = add64(v255, sx64(v261));
										v265 = cne_r(v195, splat(268435455u32 as u32));
										v268 = and_r(v265, cne_r(v195, splat(268435454u32 as u32)));
										v269 = and_r(v240, v268);
										v270 = any(&v269);
										if v270 {
											v273 = add_r(splat(5u32 as u32), v170);
											v277 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v273.0[r], v269.0[r])));
											v278 = i936ffcc34030fcc5(cx, fp.wrapping_add(33280), v269, v78, v277);
											(v296, v297) = (v269, 0u32);
											'l23: loop {
												'b35: {
													v298 = any(&v296);
													if v298 {
														v306 = clt_r(splat(v297 as u32), v199);
														v307 = and_r(v296, v306);
														v308 = any(&v307);
														if v308 {
															v311 = i919f90b4b161d25f(cx, fp.wrapping_add(33280), v307, v78, v132, v135, v138, v141, v200, v144, v118, v194, v297);
															ia79a9d610da05e71(cx, fp.wrapping_add(33280), v307, v278, v195, splat(v297 as u32), v311);
															v313 = bic_r(v307, v239);
															v314 = any(&v313);
															if v314 {
																v317 = v297.wrapping_add(1u32);
																(v296, v297) = (v313, v317);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v300 = bic_r(v269, v239);
													v301 = v227;
													v302 = and_r(v300, v301);
													v303 = any(&v302);
													if v303 {
														v320 = iaca9aa6c9c90ec8c(cx, fp.wrapping_add(33280), v302, v78, v132, v141, v200, v144, v118);
														ia79a9d610da05e71(cx, fp.wrapping_add(33280), v302, v278, v195, v199, v320);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v325 = eq64(v255, splat64((0i64 as i64) as u64));
												v326 = bic_r(v300, v325);
												v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v330 = lda_u64_o(add64(v278, splat64(600u64 as u64)), v300);
												v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2]))));
												v336 = v328;
												sta_u32_o(v335, v300, v336);
												i232a440dfe0fdfd0(cx, fp.wrapping_add(34816), v300, v278, v195, v336);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
									v286 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v240, v283), 1);
									v287 = eq64(v255, v264);
									v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
									v291 = and_r(v240, v290);
									v292 = orr_r(v239, v291);
									v293 = bic_r(v240, v292);
									v294 = any(&v293);
									if v294 {
										'b44: {
											v340 = i65cee6ed981b08a2(cx, fp.wrapping_add(35328), v293, v132, v141, v144, v118, v166);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v340), splat(4u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v293, v344), 1);
											v349 = add_r(splat(5u32 as u32), and_r(v347, splat(7)));
											v353 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v349.0[r], v293.0[r])));
											v354 = i936ffcc34030fcc5(cx, fp.wrapping_add(33280), v293, v78, v353);
											v356 = lt64s(splat64((0i64 as i64) as u64), v255);
											v357 = and_r(v293, v356);
											v358 = any(&v357);
											if v358 {
												(v369, v370) = (v357, 0u32);
												'l43: loop {
													'b57: {
														v371 = any(&v369);
														if v371 {
															v390 = clt_r(splat(v370 as u32), v199);
															v391 = and_r(v369, v390);
															v392 = any(&v391);
															if v392 {
																v395 = i919f90b4b161d25f(cx, fp.wrapping_add(33280), v391, v78, v132, v135, v138, v141, v200, v144, v118, v194, v370);
																ia79a9d610da05e71(cx, fp.wrapping_add(33280), v391, v354, v286, splat(v370 as u32), v395);
																v397 = bic_r(v391, v292);
																v398 = any(&v397);
																if v398 {
																	v401 = v370.wrapping_add(1u32);
																	(v369, v370) = (v397, v401);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v373 = bic_r(v357, v292);
													ia79a9d610da05e71(cx, fp.wrapping_add(33280), v373, v354, v286, v199, v255);
													v375 = ((-1i64 as i32) as u32);
													v377 = lda_u64(add64(v354, splat64(600u64 as u64)), v373);
													v382 = add64(v354, add64(v377, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))));
													v383 = (v375 as i32);
													sta_u32_o(v382, v373, splat(v383 as u32));
													i232a440dfe0fdfd0(cx, fp.wrapping_add(34816), v373, v354, v286, splat(v383 as u32));
													v387 = bsl_r(v373, add_r(v286, splat(1u32 as u32)), v286);
													v363 = v387;
													break 'b44;
												}
											} else {
												v363 = v286;
												break 'b44;
											}
										}
										'b59: {
											v365 = lt64s(splat64((0i64 as i64) as u64), v264);
											v366 = and_r(v293, v365);
											v367 = any(&v366);
											if v367 {
												(v408, v409) = (v366, 0u32);
												'l58: loop {
													'b72: {
														v410 = any(&v408);
														if v410 {
															v425 = clt_r(splat(v409 as u32), v199);
															v426 = and_r(v408, v425);
															v427 = any(&v426);
															if v427 {
																v430 = i919f90b4b161d25f(cx, fp.wrapping_add(33280), v426, v78, v132, v135, v138, v141, v200, v144, v118, v194, v409);
																ia79a9d610da05e71(cx, fp.wrapping_add(33280), v426, v354, v363, splat(v409 as u32), v430);
																v432 = bic_r(v426, v292);
																v433 = any(&v432);
																if v433 {
																	v436 = v409.wrapping_add(1u32);
																	(v408, v409) = (v432, v436);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v412 = bic_r(v366, v292);
													ia79a9d610da05e71(cx, fp.wrapping_add(33280), v412, v354, v363, v199, v264);
													v415 = lda_u64(add64(v354, splat64(600u64 as u64)), v412);
													sta_u32_o(add64(v354, add64(v415, cat_w(mul_r(splat(4u32 as u32), v363), R([vdupq_n_u32(0); 2])))), v412, splat((1i64 as i32) as u32));
													i232a440dfe0fdfd0(cx, fp.wrapping_add(34816), v412, v354, v363, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v406 = orr_r(v292, v293);
										v244 = v406;
										break 'b18;
									} else {
										v244 = v292;
										break 'b18;
									}
								} else {
									v244 = v239;
									break 'b18;
								}
							} else {
								v244 = v181;
								break 'b18;
							}
						}
						v245 = bic_r(v182, v244);
						v246 = any(&v245);
						if v246 {
							v440 = ceq_r(v195, splat(268435455u32 as u32));
							v441 = and_r(v245, v440);
							v442 = orr_r(v244, v441);
							v443 = bic_r(v245, v442);
							v444 = any(&v443);
							if v444 {
								'b38: {
									v447 = (((v148 as u64)) as *const u32).read_unaligned();
									v451 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v447 as u32), v118), splat(2u32 as u32))));
									v454 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v443, v451), 1);
									v456 = v454;
									v457 = i17976de484aa1d19(cx, fp.wrapping_add(33280), v443, v132, v141, v144, v118, v166, v168);
									v458 = i7fd1a43c3bf0ac0a(cx, fp.wrapping_add(33280), v443, v78, v132, v135, v138, v141, v200, v144, v147, v118, v194, v457, v166, v168);
									v460 = and_r(v227, splat(if ((v216 != 0u32)) { u32::MAX } else { 0 }));
									v461 = v460;
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										v466 = fla((fp as u64).wrapping_add(28160), 128);
										v467 = ib5fc7a8e112c98aa(cx, fp.wrapping_add(33280), v462, splat64(v78 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v144 as u64), v118, v194, v466);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v470 = v456;
									v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v473 = and_r(v443, v472);
									v474 = any(&v473);
									if v474 {
										'b60: {
											v476 = (((v201 as u64)) as *const u32).read_unaligned();
											v477 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v473, v78, v476);
											v478 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v78 as u64) as *const u8, (v478 as u64) as *mut u8, 176);
											v480 = mul_r(splat(8u32 as u32), v169);
											v483 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(2u32 as u32))));
											v485 = add64(splat64(v141 as u64), cat_w(v483, R([vdupq_n_u32(0); 2])));
											v486 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v473, v483), 1);
											v487 = i2e52dac188c36f04(cx, fp.wrapping_add(40960), v473, v478, v147, v458, v199, v486);
											v488 = mul_r(splat(8u32 as u32), v195);
											v491 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v491, 1, v473, v169);
											v497 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v497, 1, v473, v487);
											v503 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v503, 1, v473, splat(0u32 as u32));
											v509 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v509, 1, v473, splat(268435455u32 as u32));
											v515 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(4u32 as u32))));
											v517 = add64(splat64(v477 as u64), cat_w(v515, R([vdupq_n_u32(0); 2])));
											v518 = and_r(v473, v461);
											v519 = bic_r(v473, v461);
											v520 = any(&v518);
											if v520 {
												v527 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v518, v483), 1);
												v530 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(1u32 as u32))));
												v533 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v518, v530), 1);
												v535 = ifbc6126f5f295dec(cx, fp.wrapping_add(33280), v518, v78, v527, v487, sub_r(v533, splat(1u32 as u32)));
												v536 = lo::<2, 4>(v535);
												v539 = v536;
												break 'b60;
											} else {
												v539 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v515, 1, v473, bsl_r(v519, splat(0u32 as u32), v539));
											v544 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(5u32 as u32))));
											v546 = add64(splat64(v477 as u64), cat_w(v544, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v544, 1, v473, bsl_r(v519, splat(0u32 as u32), splat(1u32 as u32)));
											v551 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v551, 1, v473, splat(0u32 as u32));
											v557 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v488, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v477 as u64))) as *mut u8, v557, 1, v473, splat(0u32 as u32));
											if v520 {
												v562 = (((v204 as u64)) as *const u32).read_unaligned();
												v563 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v518, v78, v562);
												v564 = fla((fp as u64).wrapping_add(28160), 128);
												v566 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i18d667e2ff079dee(cx, fp.wrapping_add(33280), v518, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v563 as u64), v170, v564, v199, splat(if false { u32::MAX } else { 0 }), orr_r(v566, add_r(v195, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v572 = orr_r(v442, v473);
										v523 = v572;
										break 'b54;
									} else {
										v523 = v442;
										break 'b54;
									}
								}
								v524 = bic_r(v443, v523);
								v525 = any(&v524);
								if v525 {
									v574 = add_r(splat(5u32 as u32), v170);
									v578 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v92 as u64))) as *const u32, v574.0[r], v524.0[r])));
									v579 = i936ffcc34030fcc5(cx, fp.wrapping_add(33280), v524, v78, v578);
									(v582, v583) = (v524, 0u32);
									'l69: loop {
										'b80: {
											v584 = any(&v582);
											if v584 {
												v591 = clt_r(splat(v583 as u32), v199);
												v592 = and_r(v582, v591);
												v593 = any(&v592);
												if v593 {
													v596 = i919f90b4b161d25f(cx, fp.wrapping_add(33280), v592, v78, v132, v135, v138, v141, v200, v144, v118, v194, v583);
													ia79a9d610da05e71(cx, fp.wrapping_add(33280), v592, v579, v195, splat(v583 as u32), v596);
													v598 = bic_r(v592, v523);
													v599 = any(&v598);
													if v599 {
														v602 = v583.wrapping_add(1u32);
														(v582, v583) = (v598, v602);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v586 = v227;
											v587 = and_r(v524, v586);
											v588 = any(&v587);
											if v588 {
												v608 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v458), splat(2u32 as u32))));
												v611 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v587, v608), 1);
												ia79a9d610da05e71(cx, fp.wrapping_add(33280), v587, v579, v195, v199, cat_w(sub_r(splat(4294967295u32 as u32), v611), R([vdupq_n_u32(0); 2])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v617 = v470;
											v619 = lda_u64_o(add64(v579, splat64(600u64 as u64)), v524);
											v624 = add64(v579, add64(v619, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 2]))));
											v625 = v617;
											sta_u32_o(v624, v524, v625);
											i232a440dfe0fdfd0(cx, fp.wrapping_add(34816), v524, v579, v195, v625);
											v628 = and_r(v524, v461);
											v629 = any(&v628);
											if v629 {
												v631 = (((v204 as u64)) as *const u32).read_unaligned();
												v632 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v628, v78, v631);
												v633 = fla((fp as u64).wrapping_add(28160), 128);
												v634 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v78 as u64) as *const u8, (v634 as u64) as *mut u8, 176);
												v639 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
												v642 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v628, v639), 1);
												v643 = i2e52dac188c36f04(cx, fp.wrapping_add(40960), v628, v634, v147, v458, v199, v642);
												v644 = cne_r(v643, splat(4294967295u32 as u32));
												v645 = R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i18d667e2ff079dee(cx, fp.wrapping_add(33280), v628, splat64(v78 as u64), splat64(v141 as u64), splat64(v200 as u64), splat64(v632 as u64), v170, v633, v199, v644, orr_r(v645, add_r(v195, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v653 = and_r(v460, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v654 = and_r(v524, v653);
										v655 = any(&v654);
										if v655 {
											v657 = (((v204 as u64)) as *const u32).read_unaligned();
											v658 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v654, v78, v657);
											v659 = (((v201 as u64)) as *const u32).read_unaligned();
											v660 = if4d177b29973b08b(cx, fp.wrapping_add(33280), v654, v78, v659);
											v662 = (((v660.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i1547656c7d1c0432(cx, fp.wrapping_add(33280), v654, splat64(v658 as u64), splat(v662 as u32), v170, v579, v195);
											return ;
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

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3142ee1530573288(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(32768), v2, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		i056812388f808bfe(cx, fp.wrapping_add(32768), v2, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

