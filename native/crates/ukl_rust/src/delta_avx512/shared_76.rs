//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `uglycl_op`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if69a6621184b6458(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 1]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6cda3a830ab742f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32_o(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i398d144f8e5d48c3(cx, fp.wrapping_add(4608), v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R([{ let r = 0usize; vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1)) }]);
							v44 = lda_u64(v15, v38);
							v45 = i4d7a9cd66337cffc(cx, fp.wrapping_add(6144), v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = i4d7a9cd66337cffc(cx, fp.wrapping_add(6144), v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = i40daf330a1e6d770(cx, fp.wrapping_add(0), v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6d366308a67b713(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<1>) -> R<1> {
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
	let mut v190: u64;
	let mut v192: u64;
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
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v275: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: u32;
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
													v141 = i6770a020eaf78f7c(cx, fp.wrapping_add(31744), v127, a2, v99, v125);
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
							v181 = fla((fp as u64).wrapping_add(6912), 368);
							v183 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v184 = add_r(v183, splat(0u32 as u32));
							v187 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v184), 1);
							v188 = v187;
							v189 = fla((fp as u64).wrapping_add(38144), 368);
							v190 = (fp as u64).wrapping_add(49920);
							ie838cc11fbf0224e(cx, fp.wrapping_add(73728), v115, a0, a4);
							v192 = (fp as u64).wrapping_add(91648);
							core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 368);
							cpy(at((fp as u64).wrapping_add(38144), iota(0), 368), [(v190 as u64); 16], &v115, 368);
							v195 = fla((fp as u64).wrapping_add(38448), 368);
							stj_u32(v115, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
							v197 = fla((fp as u64).wrapping_add(38424), 368);
							stj_u64(v115, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
							v199 = fla((fp as u64).wrapping_add(38408), 368);
							stj_u64(v115, v188, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
							v201 = fla((fp as u64).wrapping_add(61952), 368);
							cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(38144), &v115, 368);
							v203 = fla((fp as u64).wrapping_add(18688), 368);
							cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(61952), &v115, 368);
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(18688), &v115, 368);
							v206 = i5690adb4d65f4322(cx, fp.wrapping_add(31744), v115, v181);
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
																v246 = i640592dc22b9c892(cx, fp.wrapping_add(41472), v232, a0, a4, v210);
																v247 = fla((fp as u64).wrapping_add(38144), 80);
																i2396c7b44d56350e(cx, fp.wrapping_add(41472), v232, a0, v246);
																v249 = fla((fp as u64).wrapping_add(50176), 80);
																cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v232, 80);
																v251 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(41472), v232, v247, v210, splat(v230 as u32));
																v252 = 8u32.wrapping_mul(v230);
																v253 = add_r(v183, splat(v252 as u32));
																v256 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v232, v253), 1);
																v259 = bsl_r(v232, eq64(v251, v256), v229);
																v262 = v259;
																break 'b70;
															} else {
																v262 = v229;
																break 'b70;
															}
														}
														v263 = bsl_r(v228, v262, v229);
														v264 = bic_r(v228, v211);
														v265 = any(&v264);
														if v265 {
															v267 = v230.wrapping_add(1u32);
															if v265 {
																if ((v267 < 4u32)) {
																	(v228, v229, v230) = (v264, v263, v267);
																	continue 'l64;
																} else {
																	v235 = v263;
																	break 'b65;
																}
															} else {
																v235 = v263;
																break 'b65;
															}
														} else {
															v235 = v263;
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
												v275 = i5690adb4d65f4322(cx, fp.wrapping_add(31744), v241, v181);
												(v209, v210, v211, v212) = (v241, v275, v240, v239);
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

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6df5aa4fbc77df5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32_o(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32_o(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32_o(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32_o(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i89badadf9000ceee(cx, fp.wrapping_add(4096), v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6e158abd0ffee47(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i5f240ef7425503f3(cx, fp.wrapping_add(2560), v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let mut b = bits(&v1); let mut o = [0; 16]; if b != 0 { let a = [(v14 as u64); 16]; let xs = words1(splat(v17 as u32)); let ys = words1(splat(v24.wrapping_add(a2) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v35 = (words1(v34)[first(&v1) & 15] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if720c53ec9b073ea(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i9b0f8f3b4269b548(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v9 = id89337b89e05a972(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if72de44505d898a3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v182: R<2>;
	let mut v225: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(84480), v5);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = iaa5f307f01ec3341(cx, fp.wrapping_add(84480), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = id1ba8af78dbc54b1(cx, fp.wrapping_add(84480), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(16u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					ic6a5475b0c9c1c51(cx, fp.wrapping_add(84480), v104, v55, v69, v72, false);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = if157af20bb01d583(cx, fp.wrapping_add(84480), v104, v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					i1219f4e163914fc0(cx, fp.wrapping_add(84480), v104, v118, v114);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = if157af20bb01d583(cx, fp.wrapping_add(84480), v104, v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v135 = if157af20bb01d583(cx, fp.wrapping_add(84480), v104, v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					iea6c90fe3d9a016d(cx, fp.wrapping_add(84480), v104, splat64(v135 as u64), v107, v140);
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<2> = v170; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						ibe64617d6884c653(cx, fp.wrapping_add(84480), v164, v225, v125, 24u32, v125, v188, v129, v187, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					ic6a4336c1106e023(cx, fp.wrapping_add(84480), v165, v107, splat64(v131 as u64));
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					i30591e1beb96b5f7(cx, fp.wrapping_add(84480), v165, v132, v194, splat64(v131 as u64));
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i9d38344f4e17ca70(cx, fp.wrapping_add(84480), v165, v107);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i9d38344f4e17ca70(cx, fp.wrapping_add(84480), v165, v107);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					i2eec578b71969784(cx, fp.wrapping_add(84480), v165, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, v161));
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

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7d5d0acbff2fa16(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i965ba5a8737a6838(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7eb714b5f4c65f5(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = iaa5f307f01ec3341(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id1ba8af78dbc54b1(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				ic6a5475b0c9c1c51(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if157af20bb01d583(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				i1219f4e163914fc0(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v98, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = if157af20bb01d583(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = if157af20bb01d583(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 104);
				iea6c90fe3d9a016d(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v98, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				iaf200d877c5cef32(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				ib0d4c6bc7d2baa24(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7ec550a0579596f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i4bcedc6b444b015a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = if665589187cd291b(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if855f221ae363024(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i424e3dcc36f22016(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8deec542e2b4dd5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: i64;
	let mut v31: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v43: bool;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v88: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v94: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v109: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v83: u32;
	let mut v120: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v132: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v159: u32;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u32;
	'b4: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v20 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
		v22 = cne_r(v20, splat(0u32 as u32));
		v23 = and_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add64(a1, splat64(24u64 as u64));
			v27 = lda_u64(v26, v23);
			v28 = add64(a1, splat64(32u64 as u64));
			v29 = lda_u64(v28, v23);
			v30 = ((-1i64 as i32) as i64);
			v31 = icc28323ecb52073e(cx, fp.wrapping_add(11264), v23, a0, v27, v29, splat64(v30 as u64), splat64(v30 as u64));
			(v39, v40, v41, v42) = (v23, 0u32, splat(if v17 { u32::MAX } else { 0 }), v11);
			'l3: loop {
				v43 = any(&v39);
				if v43 {
					v46 = clt_r(splat(v40 as u32), v31);
					v47 = and_r(v39, v46);
					v48 = any(&v47);
					if v48 {
						'b17: {
							v51 = lda_u64(v26, v47);
							v52 = lda_u64(v28, v47);
							v54 = i8d8fc4ebc4c5ce5c(cx, fp.wrapping_add(11264), v47, a0, v51, v52, splat64(v30 as u64), splat64(v30 as u64), splat64(((v40 as i64)) as u64));
							v55 = cne_r(v54, splat(4294967295u32 as u32));
							v56 = v55;
							v57 = and_r(v47, v56);
							v58 = any(&v57);
							if v58 {
								v61 = lda_u64(v26, v57);
								v62 = cat_w(v54, R([vdupq_n_u32(0); 1]));
								v63 = fla((fp as u64).wrapping_add(10240), 8);
								v64 = i0f5e8075edaead55(cx, fp.wrapping_add(11264), v57, a0, v61, v62, v63);
								v66 = bsl_r(v57, ceq_r(v64, splat(1u32 as u32)), v55);
								v69 = v66;
								break 'b17;
							} else {
								v69 = v55;
								break 'b17;
							}
						}
						v70 = v69;
						v71 = and_r(v47, v70);
						v72 = fla((fp as u64).wrapping_add(10240), 8);
						v73 = ld64n((fp as u64).wrapping_add(10240) as u64);
						v76 = and_r(v69, eq64(v73, a2));
						v77 = and_r(v47, v76);
						v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v41);
						v79 = orr_r(v42, v77);
						v80 = bic_r(v47, v79);
						v81 = any(&v80);
						if v81 {
							v83 = v40.wrapping_add(1u32);
							(v39, v40, v41, v42) = (v80, v83, v78, v79);
							continue 'l3;
						} else {
							(v34, v35) = (v79, v78);
							break 'b4;
						}
					} else {
						(v34, v35) = (v42, v41);
						break 'b4;
					}
				} else {
					(v34, v35) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v36 = bic_r(v4, v34);
		v37 = any(&v36);
		if v37 {
			(v90, v91, v92, v93) = (v36, 0u32, v34, v35);
			'l11: loop {
				'b20: {
					v94 = any(&v90);
					if v94 {
						v102 = lda_u32(add64(a1, splat64(52u64 as u64)), v90);
						v104 = clt_r(splat(v91 as u32), v102);
						v105 = and_r(v90, v104);
						v106 = any(&v105);
						if v106 {
							'b26: {
								v109 = (v91 as u64);
								v113 = eq64(and_r(shr64(a3, (v109 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v114 = and_r(v105, v113);
								v115 = bic_r(v105, v114);
								v116 = bic_r(v115, v92);
								v117 = any(&v116);
								if v117 {
									v120 = i06a9f006513ed901(cx, fp.wrapping_add(11264), v116, a0, a1, splat(v91 as u32));
									(v128, v129, v130, v131) = (v116, 0u32, v93, v92);
									'l25: loop {
										v132 = any(&v128);
										if v132 {
											v135 = clt_r(splat(v129 as u32), v120);
											v136 = and_r(v128, v135);
											v137 = any(&v136);
											if v137 {
												v140 = fla((fp as u64).wrapping_add(10240), 8);
												v141 = i8aa2a3e2a2e04bec(cx, fp.wrapping_add(11264), v136, a0, a1, splat(v91 as u32), v129, v140);
												v142 = ceq_r(v141, splat(1u32 as u32));
												v143 = v142;
												v144 = and_r(v136, v143);
												v145 = ld64n((fp as u64).wrapping_add(10240) as u64);
												v148 = and_r(v142, eq64(v145, a2));
												v149 = and_r(v136, v148);
												v150 = bsl_r(v149, splat(if true { u32::MAX } else { 0 }), v130);
												v151 = orr_r(v131, v149);
												v152 = bic_r(v136, v151);
												v153 = any(&v152);
												if v153 {
													v156 = v129.wrapping_add(1u32);
													(v128, v129, v130, v131) = (v152, v156, v150, v151);
													continue 'l25;
												} else {
													(v123, v124) = (v151, v150);
													break 'b26;
												}
											} else {
												(v123, v124) = (v131, v130);
												break 'b26;
											}
										} else {
											(v123, v124) = (v131, v130);
											break 'b26;
										}
									}
								} else {
									(v123, v124) = (v92, v93);
									break 'b26;
								}
							}
							v125 = bic_r(v105, v123);
							v126 = any(&v125);
							if v126 {
								v159 = v91.wrapping_add(1u32);
								(v90, v91, v92, v93) = (v125, v159, v123, v124);
								continue 'l11;
							} else {
								(v96, v97) = (v123, v124);
								break 'b20;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b20;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b20;
					}
				}
				v98 = bic_r(v36, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b12;
			}
		} else {
			v88 = v35;
			break 'b12;
		}
	}
	return v88;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if914bfc112107ef7(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i829bd6357fe52181(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9389b0a3237f5fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if94bda773ddc7de9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = ieee7fa898c92222d(cx, fp.wrapping_add(10240), v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ldg_u32_o((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9bb1bb9950c8619(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = i2fe8e3c705d20c53(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = ie011ab164365ab55(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

