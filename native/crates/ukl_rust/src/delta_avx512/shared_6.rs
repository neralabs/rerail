//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i154f1b044cd1b390(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	'b3: {
		v3 = k;
		v12 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v3);
		v14 = lda_u64(add64(a1, splat64(24u64 as u64)), v3);
		v16 = lda_u64(add64(a1, splat64(32u64 as u64)), v3);
		v17 = i9a220dcff8a87319(cx, fp.wrapping_add(19968), v3, a0, v14, v16, a2);
		v18 = ic67629a9f1363538(cx, fp.wrapping_add(29696), v3, a0, v12, v17);
		v19 = fla((fp as u64).wrapping_add(26368), 80);
		v20 = (l64(a0)[first(&v3) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			ia425407bde723d26(cx, fp.wrapping_add(29696), v3, a0, v18);
			v27 = fla((fp as u64).wrapping_add(38400), 80);
			cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(38400), &v3, 80);
			break 'b3;
		} else {
			ib040caa8e18e59c3(cx, fp.wrapping_add(29696), v3, v20, v18);
			v31 = fla((fp as u64).wrapping_add(38400), 80);
			cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(38400), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v34 = i00fee5a3f865f2c9(cx, fp.wrapping_add(29696), v3, v19, v17, splat(4u32 as u32));
		v35 = lda_u64(a1, v3);
		v37 = lda_u32_o(add64(v35, splat64(436u64 as u64)), v3);
		v39 = ne64(v34, cat_w(v37, R([vdupq_n_u32(0); 1])));
		v40 = v39;
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			v46 = lda_u32_o(add64(v44, splat64(432u64 as u64)), v41);
			v49 = bsl_r(v41, ne64(v34, cat_w(v46, R([vdupq_n_u32(0); 1]))), v39);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v39;
			break 'b6;
		}
	}
	'b9: {
		v53 = v52;
		v54 = and_r(v3, v53);
		v55 = any(&v54);
		if v55 {
			v57 = lda_u64(a1, v54);
			v59 = lda_u32_o(add64(v57, splat64(440u64 as u64)), v54);
			v62 = bsl_r(v54, ne64(v34, cat_w(v59, R([vdupq_n_u32(0); 1]))), v52);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v52;
			break 'b9;
		}
	}
	return v65;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15641cf139b81f51(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v101: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v103: R<1>;
	let mut v118: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i465bf5321966a82b(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i83cd389dbbf820d3(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = i541289c528069b0a(cx, fp.wrapping_add(3584), v37, a0, a1, a2, 2u32, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v46 = iff8aaf5e1644254b(cx, fp.wrapping_add(5632), v37, a0, v44, and_r(v25, splat(1023u32 as u32)), 8u32);
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<1, 2>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = id9600bb12a09db1e(cx, fp.wrapping_add(3584), v107, a0, a1, a2, 1u32, v97);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<1, 2>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15c095bf54b18cc4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = i03d6924f51c066ac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v7 = i569d60fd135c8603(cx, fp.wrapping_add(3072), v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i165189c2a8d57ede(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<1>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v51: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v59: bool;
	let mut v56: bool;
	let mut v62: u32;
	let mut v63: u32;
	let mut v321: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v84: u32;
	let mut v91: u32;
	let mut v98: u32;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v78: u32;
	let mut v113: u32;
	let mut v117: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v125: u32;
	let mut v129: u32;
	let mut v79: bool;
	let mut v149: u32;
	let mut v313: u32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v146: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v150: bool;
	let mut v155: u32;
	let mut v213: u32;
	let mut v214: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v237: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v185: bool;
	let mut v305: u32;
	let mut v188: u32;
	let mut v195: u32;
	let mut v199: u32;
	let mut v200: bool;
	let mut v250: u32;
	let mut v202: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v231: bool;
	let mut v247: u32;
	let mut v299: u32;
	let mut v234: u32;
	let mut v303: u32;
	let mut v259: u32;
	let mut v269: u32;
	let mut v293: bool;
	let mut v271: u32;
	let mut v296: u32;
	'b4: {
		v4 = k;
		v27 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v34, v35) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v37 = 2784u32.wrapping_add(16u32.wrapping_mul(v34));
					v40 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 != 0u32)) {
						v55 = v35;
						break 'b7;
					} else {
						v59 = ibaa39831924aa0e7(cx, fp.wrapping_add(7168), v4, a0, a1, v31, v34);
						if ((0u32 < v44)) {
							(v62, v63) = (0u32, v35);
							'l12: loop {
								'b32: {
									'b21: {
										v69 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v40.wrapping_add(v62))) as u64))) as u64)) as *const u32).read_unaligned();
										v73 = (((a0.wrapping_add(((v69.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
										v74 = v69.wrapping_add(48u32);
										if v59 {
											'b22: {
												v84 = (((a0.wrapping_add(((v69.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v84 == 0u32)) {
													v91 = 0u32;
													break 'b22;
												} else {
													if ((v84 == 2u32)) {
														v91 = 3u32;
														break 'b22;
													} else {
														v98 = (((a0.wrapping_add(((v69.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v98 == 4294967295u32)) {
															v91 = 1u32;
															break 'b22;
														} else {
															v91 = 2u32;
															break 'b22;
														}
													}
												}
											}
											if ((v91 == 3u32)) {
												v78 = v63;
												break 'b32;
											} else {
												break 'b21;
											}
										} else {
											break 'b21;
										}
									}
									icefe2280c7bf745e(cx, fp.wrapping_add(7168), v4, a0, v69);
									if ((0u32 < v73)) {
										(v108, v109, v110) = (v74, v63, 0u32);
										'l31: loop {
											'b39: {
												v113 = (((a0.wrapping_add(((v108 as u64))) as u64)) as *const u32).read_unaligned();
												v117 = (((a0.wrapping_add(((v108.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v120 = a0.wrapping_add(((v108.wrapping_add(8u32) as u64)));
												v121 = (((v120 as u64)) as *const u32).read_unaligned();
												v125 = (((a0.wrapping_add(((v108.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v129 = (((a0.wrapping_add(((v108.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v113 == 2u32)) {
													if ((((v125 & 33423360u32)) != 0u32)) {
														v141 = (((a0.wrapping_add(((v108.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
														v142 = (((v120 as u64)) as *const u32).read_unaligned();
														v146 = v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v142))));
														(v152, v153, v154) = (0u32, v146, v109);
														'l42: loop {
															'b54: {
																v155 = 17u32.wrapping_add(v152);
																if ((((v125.wrapping_shr(v155 as u32) & 1u32)) != 0u32)) {
																	v163 = (((a0.wrapping_add(((v153.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v164 = ic7d72d4b530c4c2d(cx, fp.wrapping_add(7168), v4, a0, v153, v141, 1u32);
																	v166 = (v163 & ((!v164)));
																	if ((v166 != 0u32)) {
																		v178 = (((a0.wrapping_add(((v153.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v182 = (((a0.wrapping_add(((v153.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v185 = i565b87f224a470a2(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v178, ((v182 | v166.wrapping_shl(16u32 as u32))));
																		if v185 {
																			v188 = v154.wrapping_add(1u32);
																			v170 = v188;
																			break 'b54;
																		} else {
																			v170 = v154;
																			break 'b54;
																		}
																	} else {
																		v170 = v154;
																		break 'b54;
																	}
																} else {
																	v170 = v154;
																	break 'b54;
																}
															}
															if ((v125.wrapping_shr(v155.wrapping_add(1u32) as u32) == 0u32)) {
																v149 = v170;
																break 'b39;
															} else {
																v195 = (((a0.wrapping_add(((v153.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v199 = v153.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v195))));
																v200 = any(&v4);
																if v200 {
																	v202 = v152.wrapping_add(1u32);
																	if v200 {
																		if ((v202 < 8u32)) {
																			(v152, v153, v154) = (v202, v199, v170);
																			continue 'l42;
																		} else {
																			v149 = v170;
																			break 'b39;
																		}
																	} else {
																		v149 = v170;
																		break 'b39;
																	}
																} else {
																	v149 = v170;
																	break 'b39;
																}
															}
														}
													} else {
														v149 = v109;
														break 'b39;
													}
												} else {
													v149 = v109;
													break 'b39;
												}
											}
											'b51: {
												v150 = any(&v4);
												if v150 {
													'b57: {
														if ((v113 != 5u32)) {
															if ((v113 != 7u32)) {
																if ((v113 != 9u32)) {
																	if ((((v125 & 255u32)) == 255u32)) {
																		if ((v129 != 0u32)) {
																			v231 = i565b87f224a470a2(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v117, ((v121 | v129.wrapping_shl(16u32 as u32))));
																			if v231 {
																				v234 = v149.wrapping_add(1u32);
																				v237 = v234;
																				break 'b57;
																			} else {
																				v237 = v149;
																				break 'b57;
																			}
																		} else {
																			v237 = v149;
																			break 'b57;
																		}
																	} else {
																		v237 = v149;
																		break 'b57;
																	}
																} else {
																	v237 = v149;
																	break 'b57;
																}
															} else {
																v237 = v149;
																break 'b57;
															}
														} else {
															v237 = v149;
															break 'b57;
														}
													}
													'b76: {
														if v150 {
															if ((0u32 < v121)) {
																(v239, v240) = (0u32, 0u32);
																'l83: loop {
																	'b100: {
																		'b95: {
																			v247 = (((a0.wrapping_add(((v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v239)))) as u64))) as u64)) as *const u32).read_unaligned();
																			if ((v247 == 1u32)) {
																				break 'b95;
																			} else {
																				if ((v247 == 4u32)) {
																					break 'b95;
																				} else {
																					if ((v247 == 5u32)) {
																						break 'b95;
																					} else {
																						v269 = v240;
																						break 'b100;
																					}
																				}
																			}
																		}
																		v259 = (v240 | 1u32.wrapping_shl(v239 as u32));
																		v269 = v259;
																		break 'b100;
																	}
																	if v150 {
																		v271 = v239.wrapping_add(1u32);
																		if v150 {
																			if ((v271 < v121)) {
																				(v239, v240) = (v271, v269);
																				continue 'l83;
																			} else {
																				v250 = v269;
																				break 'b76;
																			}
																		} else {
																			v250 = v269;
																			break 'b76;
																		}
																	} else {
																		v250 = v269;
																		break 'b76;
																	}
																}
															} else {
																v250 = 0u32;
																break 'b76;
															}
														} else {
															v250 = 0u32;
															break 'b76;
														}
													}
													'b94: {
														if ((v113 == 1u32)) {
															if ((((v125.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																if ((((v125 & 255u32)) == 255u32)) {
																	if ((v250 != 0u32)) {
																		v293 = i565b87f224a470a2(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v117, ((v121 | v250.wrapping_shl(16u32 as u32))));
																		if v293 {
																			v296 = v237.wrapping_add(1u32);
																			v299 = v296;
																			break 'b94;
																		} else {
																			v299 = v237;
																			break 'b94;
																		}
																	} else {
																		v299 = v237;
																		break 'b94;
																	}
																} else {
																	v299 = v237;
																	break 'b94;
																}
															} else {
																v299 = v237;
																break 'b94;
															}
														} else {
															v299 = v237;
															break 'b94;
														}
													}
													v303 = v108.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v121))));
													(v213, v214) = (v303, v299);
													break 'b51;
												} else {
													(v213, v214) = (v108, v149);
													break 'b51;
												}
											}
											if v150 {
												v305 = v110.wrapping_add(1u32);
												if v150 {
													if ((v305 < v73)) {
														(v108, v109, v110) = (v213, v214, v305);
														continue 'l31;
													} else {
														v78 = v214;
														break 'b32;
													}
												} else {
													v78 = v214;
													break 'b32;
												}
											} else {
												v78 = v214;
												break 'b32;
											}
										}
									} else {
										v78 = v63;
										break 'b32;
									}
								}
								v79 = any(&v4);
								if v79 {
									v313 = v62.wrapping_add(1u32);
									if v79 {
										if ((v313 < v44)) {
											(v62, v63) = (v313, v78);
											continue 'l12;
										} else {
											v55 = v78;
											break 'b7;
										}
									} else {
										v55 = v78;
										break 'b7;
									}
								} else {
									v55 = v78;
									break 'b7;
								}
							}
						} else {
							v55 = v35;
							break 'b7;
						}
					}
				}
				v56 = any(&v4);
				if v56 {
					v321 = v34.wrapping_add(1u32);
					if v56 {
						if ((v321 < a1)) {
							(v34, v35) = (v321, v55);
							continue 'l3;
						} else {
							v51 = v55;
							break 'b4;
						}
					} else {
						v51 = v55;
						break 'b4;
					}
				} else {
					v51 = v55;
					break 'b4;
				}
			}
		} else {
			v51 = 0u32;
			break 'b4;
		}
	}
	return v51;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i165eba191b2a9193(cx: Cx) {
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
	i841b86b9761f5f5a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1693462925f426ae(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: u64;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i51da04c1034f8ae8(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i51da04c1034f8ae8(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i169cf7cc9e3268f2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v41: R<1>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v135: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v140: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	let mut v297: u32;
	let mut v302: u64;
	let mut v303: u32;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u64;
	let mut v359: u32;
	let mut v360: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v436: u64;
	let mut v440: u32;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v462: u32;
	let mut v463: u64;
	let mut v466: u32;
	let mut v467: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v486: u32;
	let mut v487: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u32;
	let mut v507: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v514: u32;
	let mut v515: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v534: u32;
	let mut v535: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v546: u32;
	let mut v547: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v554: u32;
	let mut v555: u64;
	let mut v558: u32;
	let mut v559: u64;
	let mut v562: u32;
	let mut v563: u64;
	let mut v566: u32;
	let mut v567: u64;
	let mut v570: u32;
	let mut v571: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v579: u64;
	let mut v583: u32;
	let mut v588: u64;
	let mut v589: u32;
	let mut v590: u64;
	let mut v593: u32;
	let mut v594: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v601: u32;
	let mut v602: u64;
	let mut v605: u32;
	let mut v606: u64;
	let mut v609: u32;
	let mut v610: u64;
	let mut v613: u32;
	let mut v614: u64;
	let mut v617: u32;
	let mut v618: u64;
	let mut v621: u32;
	let mut v622: u64;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: u32;
	let mut v630: u64;
	let mut v633: u32;
	let mut v634: u64;
	let mut v637: u32;
	let mut v638: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v645: u32;
	let mut v646: u64;
	let mut v649: u32;
	let mut v650: u64;
	let mut v653: u32;
	let mut v654: u64;
	let mut v657: u32;
	let mut v658: u64;
	let mut v661: u32;
	let mut v662: u64;
	let mut v665: u32;
	let mut v666: u64;
	let mut v669: u32;
	let mut v670: u64;
	let mut v673: u32;
	let mut v674: u64;
	let mut v677: u32;
	let mut v678: u64;
	let mut v681: u32;
	let mut v682: u64;
	let mut v685: u32;
	let mut v686: u64;
	let mut v689: u32;
	let mut v690: u64;
	let mut v693: u32;
	let mut v694: u64;
	let mut v697: u32;
	let mut v698: u64;
	let mut v701: u32;
	let mut v702: u64;
	let mut v705: u32;
	let mut v706: u64;
	let mut v709: u32;
	let mut v710: u64;
	let mut v713: u32;
	let mut v714: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v722: u64;
	let mut v726: u32;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: u64;
	let mut v736: u32;
	let mut v737: u64;
	let mut v740: u32;
	let mut v741: u64;
	let mut v744: u32;
	let mut v745: u64;
	let mut v748: u32;
	let mut v749: u64;
	let mut v752: u32;
	let mut v753: u64;
	let mut v756: u32;
	let mut v757: u64;
	let mut v760: u32;
	let mut v761: u64;
	let mut v764: u32;
	let mut v765: u64;
	let mut v768: u32;
	let mut v769: u64;
	let mut v772: u32;
	let mut v773: u64;
	let mut v776: u32;
	let mut v777: u64;
	let mut v780: u32;
	let mut v781: u64;
	let mut v784: u32;
	let mut v785: u64;
	let mut v788: u32;
	let mut v789: u64;
	let mut v792: u32;
	let mut v793: u64;
	let mut v796: u32;
	let mut v797: u64;
	let mut v800: u32;
	let mut v801: u64;
	let mut v804: u32;
	let mut v805: u64;
	let mut v808: u32;
	let mut v809: u64;
	let mut v812: u32;
	let mut v813: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v820: u32;
	let mut v821: u64;
	let mut v824: u32;
	let mut v825: u64;
	let mut v828: u32;
	let mut v829: u64;
	let mut v832: u32;
	let mut v833: u64;
	let mut v836: u32;
	let mut v837: u64;
	let mut v840: u32;
	let mut v841: u64;
	let mut v844: u32;
	let mut v845: u64;
	let mut v848: u32;
	let mut v849: u64;
	let mut v852: u32;
	let mut v853: u64;
	let mut v856: u32;
	let mut v857: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: u64;
	let mut v879: u32;
	let mut v880: u64;
	let mut v883: u32;
	let mut v884: u64;
	let mut v887: u32;
	let mut v888: u64;
	let mut v891: u32;
	let mut v892: u64;
	let mut v895: u32;
	let mut v896: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v903: u32;
	let mut v904: u64;
	let mut v907: u32;
	let mut v908: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v915: u32;
	let mut v916: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v927: u32;
	let mut v928: u64;
	let mut v931: u32;
	let mut v932: u64;
	let mut v935: u32;
	let mut v936: u64;
	let mut v939: u32;
	let mut v940: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v947: u32;
	let mut v948: u64;
	let mut v951: u32;
	let mut v952: u64;
	let mut v955: u32;
	let mut v956: u64;
	let mut v959: u32;
	let mut v960: u64;
	let mut v963: u32;
	let mut v964: u64;
	let mut v967: u32;
	let mut v968: u64;
	let mut v971: u32;
	let mut v972: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v979: u32;
	let mut v980: u64;
	let mut v983: u32;
	let mut v984: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v991: u32;
	let mut v992: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v999: u32;
	let mut v1000: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1008: u64;
	let mut v1012: u32;
	let mut v1017: u64;
	let mut v1018: u32;
	let mut v1019: u64;
	let mut v1022: u32;
	let mut v1023: u64;
	let mut v1026: u32;
	let mut v1027: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1034: u32;
	let mut v1035: u64;
	let mut v1038: u32;
	let mut v1039: u64;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1046: u32;
	let mut v1047: u64;
	let mut v1050: u32;
	let mut v1051: u64;
	let mut v1054: u32;
	let mut v1055: u64;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1074: u32;
	let mut v1075: u64;
	let mut v1078: u32;
	let mut v1079: u64;
	let mut v1082: u32;
	let mut v1083: u64;
	let mut v1086: u32;
	let mut v1087: u64;
	let mut v1090: u32;
	let mut v1091: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1098: u32;
	let mut v1099: u64;
	let mut v1102: u32;
	let mut v1103: u64;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1110: u32;
	let mut v1111: u64;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1130: u32;
	let mut v1131: u64;
	let mut v1134: u32;
	let mut v1135: u64;
	let mut v1138: u32;
	let mut v1139: u64;
	let mut v1142: u32;
	let mut v1143: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1151: u64;
	let mut v1155: u32;
	let mut v1160: u64;
	let mut v1161: u32;
	let mut v1162: u64;
	let mut v1165: u32;
	let mut v1166: u64;
	let mut v1169: u32;
	let mut v1170: u64;
	let mut v1173: u32;
	let mut v1174: u64;
	let mut v1177: u32;
	let mut v1178: u64;
	let mut v1181: u32;
	let mut v1182: u64;
	let mut v1185: u32;
	let mut v1186: u64;
	let mut v1189: u32;
	let mut v1190: u64;
	let mut v1193: u32;
	let mut v1194: u64;
	let mut v1197: u32;
	let mut v1198: u64;
	let mut v1201: u32;
	let mut v1202: u64;
	let mut v1205: u32;
	let mut v1206: u64;
	let mut v1209: u32;
	let mut v1210: u64;
	let mut v1213: u32;
	let mut v1214: u64;
	let mut v1217: u32;
	let mut v1218: u64;
	let mut v1221: u32;
	let mut v1222: u64;
	let mut v1225: u32;
	let mut v1226: u64;
	let mut v1229: u32;
	let mut v1230: u64;
	let mut v1233: u32;
	let mut v1234: u64;
	let mut v1237: u32;
	let mut v1238: u64;
	let mut v1241: u32;
	let mut v1242: u64;
	let mut v1245: u32;
	let mut v1246: u64;
	let mut v1249: u32;
	let mut v1250: u64;
	let mut v1253: u32;
	let mut v1254: u64;
	let mut v1257: u32;
	let mut v1258: u64;
	let mut v1261: u32;
	let mut v1262: u64;
	let mut v1265: u32;
	let mut v1266: u64;
	let mut v1269: u32;
	let mut v1270: u64;
	let mut v1273: u32;
	let mut v1274: u64;
	let mut v1277: u32;
	let mut v1278: u64;
	let mut v1281: u32;
	let mut v1282: u64;
	let mut v1285: u32;
	let mut v1286: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1294: u64;
	let mut v1298: u32;
	let mut v1303: u64;
	let mut v1304: u32;
	let mut v1305: u64;
	let mut v1308: u32;
	let mut v1309: u64;
	let mut v1312: u32;
	let mut v1313: u64;
	let mut v1316: u32;
	let mut v1317: u64;
	let mut v1320: u32;
	let mut v1321: u64;
	let mut v1324: u32;
	let mut v1325: u64;
	let mut v1328: u32;
	let mut v1329: u64;
	let mut v1332: u32;
	let mut v1333: u64;
	let mut v1336: u32;
	let mut v1337: u64;
	let mut v1340: u32;
	let mut v1341: u64;
	let mut v1344: u32;
	let mut v1345: u64;
	let mut v1348: u32;
	let mut v1349: u64;
	let mut v1352: u32;
	let mut v1353: u64;
	let mut v1356: u32;
	let mut v1357: u64;
	let mut v1360: u32;
	let mut v1361: u64;
	let mut v1364: u32;
	let mut v1365: u64;
	let mut v1368: u32;
	let mut v1369: u64;
	let mut v1372: u32;
	let mut v1373: u64;
	let mut v1376: u32;
	let mut v1377: u64;
	let mut v1380: u32;
	let mut v1381: u64;
	let mut v1384: u32;
	let mut v1385: u64;
	let mut v1388: u32;
	let mut v1389: u64;
	let mut v1392: u32;
	let mut v1393: u64;
	let mut v1396: u32;
	let mut v1397: u64;
	let mut v1400: u32;
	let mut v1401: u64;
	let mut v1404: u32;
	let mut v1405: u64;
	let mut v1408: u32;
	let mut v1409: u64;
	let mut v1412: u32;
	let mut v1413: u64;
	let mut v1416: u32;
	let mut v1417: u64;
	let mut v1420: u32;
	let mut v1421: u64;
	let mut v1424: u32;
	let mut v1425: u64;
	let mut v1428: u32;
	let mut v1429: u64;
	let mut v1432: u32;
	let mut v1433: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1437: u64;
	v41 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (fp as u64).wrapping_add(7936);
	v99 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v41);
	v101 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v101 as u64) as *const u8, (v99 as u64) as *mut u8, 176);
	core::ptr::copy((v99 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = (((v99.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v106 = if762121b01fc084b(cx, fp.wrapping_add(20480), v41, a27);
	if ((v106 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v110 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v41, v106);
			v114 = a1.wrapping_add((((v106.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v117 = a2.wrapping_add(((v106.wrapping_mul(v96) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = a4.wrapping_add(v123);
			v125 = a5.wrapping_add(v123);
			v127 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v128 = (v127 != 0u32);
			if v128 {
				v135 = v128;
				break 'b5;
			} else {
				v132 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v133 = (v132 != 0u32);
				v135 = v133;
				break 'b5;
			}
		}
		if v135 {
			return ;
		} else {
			v140 = add_r(splat(a27.wrapping_sub(v110).wrapping_mul(16u32) as u32), a28);
			v145 = (((v124.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v147 = cge_r(v140, splat(v145 as u32));
			v148 = and_r(v41, v147);
			v149 = bic_r(v41, v148);
			v150 = any(&v149);
			if v150 {
				'b12: {
					v152 = v117.wrapping_add(16u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v159 = v114.wrapping_add(16u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v160);
						(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v164 = (((v159 as u64)) as *const u32).read_unaligned();
						v165 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v164);
						(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v168 = (((v159 as u64)) as *const u32).read_unaligned();
						v169 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v168);
						(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v172 = (((v159 as u64)) as *const u32).read_unaligned();
						v173 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v172);
						(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v176 = (((v159 as u64)) as *const u32).read_unaligned();
						v177 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v176);
						(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v180 = (((v159 as u64)) as *const u32).read_unaligned();
						v181 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v180);
						(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v184 = (((v159 as u64)) as *const u32).read_unaligned();
						v185 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v184);
						(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v188 = (((v159 as u64)) as *const u32).read_unaligned();
						v189 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v188);
						(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v192 = (((v159 as u64)) as *const u32).read_unaligned();
						v193 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v192);
						(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v196 = (((v159 as u64)) as *const u32).read_unaligned();
						v197 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v196);
						(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v200 = (((v159 as u64)) as *const u32).read_unaligned();
						v201 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v200);
						(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v204 = (((v159 as u64)) as *const u32).read_unaligned();
						v205 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v204);
						(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v208 = (((v159 as u64)) as *const u32).read_unaligned();
						v209 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v208);
						(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v212 = (((v159 as u64)) as *const u32).read_unaligned();
						v213 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v212);
						(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v216 = (((v159 as u64)) as *const u32).read_unaligned();
						v217 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v216);
						(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v220 = (((v159 as u64)) as *const u32).read_unaligned();
						v221 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v220);
						(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v224 = (((v159 as u64)) as *const u32).read_unaligned();
						v225 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v224);
						(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v228 = (((v159 as u64)) as *const u32).read_unaligned();
						v229 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v228);
						(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v232 = (((v159 as u64)) as *const u32).read_unaligned();
						v233 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v232);
						(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v236 = (((v159 as u64)) as *const u32).read_unaligned();
						v237 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v236);
						(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v240 = (((v159 as u64)) as *const u32).read_unaligned();
						v241 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v240);
						(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v244 = (((v159 as u64)) as *const u32).read_unaligned();
						v245 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v244);
						(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v248 = (((v159 as u64)) as *const u32).read_unaligned();
						v249 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v248);
						(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v252 = (((v159 as u64)) as *const u32).read_unaligned();
						v253 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v252);
						(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v256 = (((v159 as u64)) as *const u32).read_unaligned();
						v257 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v256);
						(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v260 = (((v159 as u64)) as *const u32).read_unaligned();
						v261 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v260);
						(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v264 = (((v159 as u64)) as *const u32).read_unaligned();
						v265 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v264);
						(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v268 = (((v159 as u64)) as *const u32).read_unaligned();
						v269 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v268);
						(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v272 = (((v159 as u64)) as *const u32).read_unaligned();
						v273 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v272);
						(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v276 = (((v159 as u64)) as *const u32).read_unaligned();
						v277 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v276);
						(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v280 = (((v159 as u64)) as *const u32).read_unaligned();
						v281 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v280);
						(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v284 = (((v159 as u64)) as *const u32).read_unaligned();
						v285 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v284);
						(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v288 = (((v159 as u64)) as *const u32).read_unaligned();
						v289 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v288);
						v290 = (((v159 as u64)) as *const u32).read_unaligned();
						v291 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v290);
						v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v289, v293);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v297 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v302 = v114.wrapping_add(20u64);
						v303 = (((v302 as u64)) as *const u32).read_unaligned();
						v304 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v303);
						(((v304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v307 = (((v302 as u64)) as *const u32).read_unaligned();
						v308 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v307);
						(((v308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v311 = (((v302 as u64)) as *const u32).read_unaligned();
						v312 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v311);
						(((v312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v315 = (((v302 as u64)) as *const u32).read_unaligned();
						v316 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v315);
						(((v316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v319 = (((v302 as u64)) as *const u32).read_unaligned();
						v320 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v319);
						(((v320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v323 = (((v302 as u64)) as *const u32).read_unaligned();
						v324 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v323);
						(((v324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v327 = (((v302 as u64)) as *const u32).read_unaligned();
						v328 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v327);
						(((v328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v331 = (((v302 as u64)) as *const u32).read_unaligned();
						v332 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v331);
						(((v332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v335 = (((v302 as u64)) as *const u32).read_unaligned();
						v336 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v335);
						(((v336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v339 = (((v302 as u64)) as *const u32).read_unaligned();
						v340 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v339);
						(((v340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v343 = (((v302 as u64)) as *const u32).read_unaligned();
						v344 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v343);
						(((v344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v347 = (((v302 as u64)) as *const u32).read_unaligned();
						v348 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v347);
						(((v348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v351 = (((v302 as u64)) as *const u32).read_unaligned();
						v352 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v351);
						(((v352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v355 = (((v302 as u64)) as *const u32).read_unaligned();
						v356 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v355);
						(((v356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v359 = (((v302 as u64)) as *const u32).read_unaligned();
						v360 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v359);
						(((v360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v363 = (((v302 as u64)) as *const u32).read_unaligned();
						v364 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v363);
						(((v364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v367 = (((v302 as u64)) as *const u32).read_unaligned();
						v368 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v367);
						(((v368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v371 = (((v302 as u64)) as *const u32).read_unaligned();
						v372 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v371);
						(((v372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v375 = (((v302 as u64)) as *const u32).read_unaligned();
						v376 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v375);
						(((v376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v379 = (((v302 as u64)) as *const u32).read_unaligned();
						v380 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v379);
						(((v380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v383 = (((v302 as u64)) as *const u32).read_unaligned();
						v384 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v383);
						(((v384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v387 = (((v302 as u64)) as *const u32).read_unaligned();
						v388 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v387);
						(((v388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v391 = (((v302 as u64)) as *const u32).read_unaligned();
						v392 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v391);
						(((v392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v395 = (((v302 as u64)) as *const u32).read_unaligned();
						v396 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v395);
						(((v396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v399 = (((v302 as u64)) as *const u32).read_unaligned();
						v400 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v399);
						(((v400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v403 = (((v302 as u64)) as *const u32).read_unaligned();
						v404 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v403);
						(((v404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v407 = (((v302 as u64)) as *const u32).read_unaligned();
						v408 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v407);
						(((v408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v411 = (((v302 as u64)) as *const u32).read_unaligned();
						v412 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v411);
						(((v412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v415 = (((v302 as u64)) as *const u32).read_unaligned();
						v416 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v415);
						(((v416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v419 = (((v302 as u64)) as *const u32).read_unaligned();
						v420 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v419);
						(((v420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v423 = (((v302 as u64)) as *const u32).read_unaligned();
						v424 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v423);
						(((v424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v427 = (((v302 as u64)) as *const u32).read_unaligned();
						v428 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v427);
						(((v428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v431 = (((v302 as u64)) as *const u32).read_unaligned();
						v432 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v431);
						v433 = (((v302 as u64)) as *const u32).read_unaligned();
						v434 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v433);
						v436 = (((v434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v432, v436);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v440 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v440.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v445 = v114.wrapping_add(24u64);
						v446 = (((v445 as u64)) as *const u32).read_unaligned();
						v447 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v446);
						(((v447.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v450 = (((v445 as u64)) as *const u32).read_unaligned();
						v451 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v450);
						(((v451.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v454 = (((v445 as u64)) as *const u32).read_unaligned();
						v455 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v454);
						(((v455.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v458 = (((v445 as u64)) as *const u32).read_unaligned();
						v459 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v458);
						(((v459.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v462 = (((v445 as u64)) as *const u32).read_unaligned();
						v463 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v462);
						(((v463.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v466 = (((v445 as u64)) as *const u32).read_unaligned();
						v467 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v466);
						(((v467.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v470 = (((v445 as u64)) as *const u32).read_unaligned();
						v471 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v470);
						(((v471.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v474 = (((v445 as u64)) as *const u32).read_unaligned();
						v475 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v474);
						(((v475.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v478 = (((v445 as u64)) as *const u32).read_unaligned();
						v479 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v478);
						(((v479.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v482 = (((v445 as u64)) as *const u32).read_unaligned();
						v483 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v482);
						(((v483.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v486 = (((v445 as u64)) as *const u32).read_unaligned();
						v487 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v486);
						(((v487.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v490 = (((v445 as u64)) as *const u32).read_unaligned();
						v491 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v490);
						(((v491.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v494 = (((v445 as u64)) as *const u32).read_unaligned();
						v495 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v494);
						(((v495.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v498 = (((v445 as u64)) as *const u32).read_unaligned();
						v499 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v498);
						(((v499.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v502 = (((v445 as u64)) as *const u32).read_unaligned();
						v503 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v502);
						(((v503.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v506 = (((v445 as u64)) as *const u32).read_unaligned();
						v507 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v506);
						(((v507.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v510 = (((v445 as u64)) as *const u32).read_unaligned();
						v511 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v510);
						(((v511.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v514 = (((v445 as u64)) as *const u32).read_unaligned();
						v515 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v514);
						(((v515.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v518 = (((v445 as u64)) as *const u32).read_unaligned();
						v519 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v518);
						(((v519.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v522 = (((v445 as u64)) as *const u32).read_unaligned();
						v523 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v522);
						(((v523.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v526 = (((v445 as u64)) as *const u32).read_unaligned();
						v527 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v526);
						(((v527.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v530 = (((v445 as u64)) as *const u32).read_unaligned();
						v531 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v530);
						(((v531.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v534 = (((v445 as u64)) as *const u32).read_unaligned();
						v535 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v534);
						(((v535.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v538 = (((v445 as u64)) as *const u32).read_unaligned();
						v539 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v538);
						(((v539.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v542 = (((v445 as u64)) as *const u32).read_unaligned();
						v543 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v542);
						(((v543.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v546 = (((v445 as u64)) as *const u32).read_unaligned();
						v547 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v546);
						(((v547.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v550 = (((v445 as u64)) as *const u32).read_unaligned();
						v551 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v550);
						(((v551.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v554 = (((v445 as u64)) as *const u32).read_unaligned();
						v555 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v554);
						(((v555.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v558 = (((v445 as u64)) as *const u32).read_unaligned();
						v559 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v558);
						(((v559.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v562 = (((v445 as u64)) as *const u32).read_unaligned();
						v563 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v562);
						(((v563.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v566 = (((v445 as u64)) as *const u32).read_unaligned();
						v567 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v566);
						(((v567.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v570 = (((v445 as u64)) as *const u32).read_unaligned();
						v571 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v570);
						(((v571.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v574 = (((v445 as u64)) as *const u32).read_unaligned();
						v575 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v574);
						v576 = (((v445 as u64)) as *const u32).read_unaligned();
						v577 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v576);
						v579 = (((v577.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v575, v579);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v583 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v583.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v588 = v114.wrapping_add(28u64);
						v589 = (((v588 as u64)) as *const u32).read_unaligned();
						v590 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v589);
						(((v590.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v593 = (((v588 as u64)) as *const u32).read_unaligned();
						v594 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v593);
						(((v594.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v597 = (((v588 as u64)) as *const u32).read_unaligned();
						v598 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v597);
						(((v598.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v601 = (((v588 as u64)) as *const u32).read_unaligned();
						v602 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v601);
						(((v602.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v605 = (((v588 as u64)) as *const u32).read_unaligned();
						v606 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v605);
						(((v606.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v609 = (((v588 as u64)) as *const u32).read_unaligned();
						v610 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v609);
						(((v610.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v613 = (((v588 as u64)) as *const u32).read_unaligned();
						v614 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v613);
						(((v614.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v617 = (((v588 as u64)) as *const u32).read_unaligned();
						v618 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v617);
						(((v618.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v621 = (((v588 as u64)) as *const u32).read_unaligned();
						v622 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v621);
						(((v622.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v625 = (((v588 as u64)) as *const u32).read_unaligned();
						v626 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v625);
						(((v626.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v629 = (((v588 as u64)) as *const u32).read_unaligned();
						v630 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v629);
						(((v630.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v633 = (((v588 as u64)) as *const u32).read_unaligned();
						v634 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v633);
						(((v634.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v637 = (((v588 as u64)) as *const u32).read_unaligned();
						v638 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v637);
						(((v638.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v641 = (((v588 as u64)) as *const u32).read_unaligned();
						v642 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v641);
						(((v642.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v645 = (((v588 as u64)) as *const u32).read_unaligned();
						v646 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v645);
						(((v646.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v649 = (((v588 as u64)) as *const u32).read_unaligned();
						v650 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v649);
						(((v650.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v653 = (((v588 as u64)) as *const u32).read_unaligned();
						v654 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v653);
						(((v654.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v657 = (((v588 as u64)) as *const u32).read_unaligned();
						v658 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v657);
						(((v658.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v661 = (((v588 as u64)) as *const u32).read_unaligned();
						v662 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v661);
						(((v662.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v665 = (((v588 as u64)) as *const u32).read_unaligned();
						v666 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v665);
						(((v666.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v669 = (((v588 as u64)) as *const u32).read_unaligned();
						v670 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v669);
						(((v670.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v673 = (((v588 as u64)) as *const u32).read_unaligned();
						v674 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v673);
						(((v674.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v677 = (((v588 as u64)) as *const u32).read_unaligned();
						v678 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v677);
						(((v678.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v681 = (((v588 as u64)) as *const u32).read_unaligned();
						v682 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v681);
						(((v682.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v685 = (((v588 as u64)) as *const u32).read_unaligned();
						v686 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v685);
						(((v686.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v689 = (((v588 as u64)) as *const u32).read_unaligned();
						v690 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v689);
						(((v690.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v693 = (((v588 as u64)) as *const u32).read_unaligned();
						v694 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v693);
						(((v694.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v697 = (((v588 as u64)) as *const u32).read_unaligned();
						v698 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v697);
						(((v698.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v701 = (((v588 as u64)) as *const u32).read_unaligned();
						v702 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v701);
						(((v702.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v705 = (((v588 as u64)) as *const u32).read_unaligned();
						v706 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v705);
						(((v706.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v709 = (((v588 as u64)) as *const u32).read_unaligned();
						v710 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v709);
						(((v710.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v713 = (((v588 as u64)) as *const u32).read_unaligned();
						v714 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v713);
						(((v714.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v717 = (((v588 as u64)) as *const u32).read_unaligned();
						v718 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v717);
						v719 = (((v588 as u64)) as *const u32).read_unaligned();
						v720 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v719);
						v722 = (((v720.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v718, v722);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v726 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v726.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v731 = v114.wrapping_add(32u64);
						v732 = (((v731 as u64)) as *const u32).read_unaligned();
						v733 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v732);
						(((v733.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v736 = (((v731 as u64)) as *const u32).read_unaligned();
						v737 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v736);
						(((v737.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v740 = (((v731 as u64)) as *const u32).read_unaligned();
						v741 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v740);
						(((v741.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v744 = (((v731 as u64)) as *const u32).read_unaligned();
						v745 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v744);
						(((v745.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v748 = (((v731 as u64)) as *const u32).read_unaligned();
						v749 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v748);
						(((v749.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v752 = (((v731 as u64)) as *const u32).read_unaligned();
						v753 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v752);
						(((v753.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v756 = (((v731 as u64)) as *const u32).read_unaligned();
						v757 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v756);
						(((v757.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v760 = (((v731 as u64)) as *const u32).read_unaligned();
						v761 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v760);
						(((v761.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v764 = (((v731 as u64)) as *const u32).read_unaligned();
						v765 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v764);
						(((v765.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v768 = (((v731 as u64)) as *const u32).read_unaligned();
						v769 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v768);
						(((v769.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v772 = (((v731 as u64)) as *const u32).read_unaligned();
						v773 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v772);
						(((v773.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v776 = (((v731 as u64)) as *const u32).read_unaligned();
						v777 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v776);
						(((v777.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v780 = (((v731 as u64)) as *const u32).read_unaligned();
						v781 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v780);
						(((v781.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v784 = (((v731 as u64)) as *const u32).read_unaligned();
						v785 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v784);
						(((v785.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v788 = (((v731 as u64)) as *const u32).read_unaligned();
						v789 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v788);
						(((v789.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v792 = (((v731 as u64)) as *const u32).read_unaligned();
						v793 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v792);
						(((v793.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v796 = (((v731 as u64)) as *const u32).read_unaligned();
						v797 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v796);
						(((v797.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v800 = (((v731 as u64)) as *const u32).read_unaligned();
						v801 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v800);
						(((v801.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v804 = (((v731 as u64)) as *const u32).read_unaligned();
						v805 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v804);
						(((v805.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v808 = (((v731 as u64)) as *const u32).read_unaligned();
						v809 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v808);
						(((v809.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v812 = (((v731 as u64)) as *const u32).read_unaligned();
						v813 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v812);
						(((v813.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v816 = (((v731 as u64)) as *const u32).read_unaligned();
						v817 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v816);
						(((v817.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v820 = (((v731 as u64)) as *const u32).read_unaligned();
						v821 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v820);
						(((v821.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v824 = (((v731 as u64)) as *const u32).read_unaligned();
						v825 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v824);
						(((v825.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v828 = (((v731 as u64)) as *const u32).read_unaligned();
						v829 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v828);
						(((v829.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v832 = (((v731 as u64)) as *const u32).read_unaligned();
						v833 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v832);
						(((v833.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v836 = (((v731 as u64)) as *const u32).read_unaligned();
						v837 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v836);
						(((v837.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v840 = (((v731 as u64)) as *const u32).read_unaligned();
						v841 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v840);
						(((v841.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v844 = (((v731 as u64)) as *const u32).read_unaligned();
						v845 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v844);
						(((v845.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v848 = (((v731 as u64)) as *const u32).read_unaligned();
						v849 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v848);
						(((v849.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v852 = (((v731 as u64)) as *const u32).read_unaligned();
						v853 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v852);
						(((v853.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v856 = (((v731 as u64)) as *const u32).read_unaligned();
						v857 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v856);
						(((v857.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v860 = (((v731 as u64)) as *const u32).read_unaligned();
						v861 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v860);
						v862 = (((v731 as u64)) as *const u32).read_unaligned();
						v863 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v862);
						v865 = (((v863.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v861, v865);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v869 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v869.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v874 = v114.wrapping_add(36u64);
						v875 = (((v874 as u64)) as *const u32).read_unaligned();
						v876 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v875);
						(((v876.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v879 = (((v874 as u64)) as *const u32).read_unaligned();
						v880 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v879);
						(((v880.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v883 = (((v874 as u64)) as *const u32).read_unaligned();
						v884 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v883);
						(((v884.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v887 = (((v874 as u64)) as *const u32).read_unaligned();
						v888 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v887);
						(((v888.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v891 = (((v874 as u64)) as *const u32).read_unaligned();
						v892 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v891);
						(((v892.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v895 = (((v874 as u64)) as *const u32).read_unaligned();
						v896 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v895);
						(((v896.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v899 = (((v874 as u64)) as *const u32).read_unaligned();
						v900 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v899);
						(((v900.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v903 = (((v874 as u64)) as *const u32).read_unaligned();
						v904 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v903);
						(((v904.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v907 = (((v874 as u64)) as *const u32).read_unaligned();
						v908 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v907);
						(((v908.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v911 = (((v874 as u64)) as *const u32).read_unaligned();
						v912 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v911);
						(((v912.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v915 = (((v874 as u64)) as *const u32).read_unaligned();
						v916 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v915);
						(((v916.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v919 = (((v874 as u64)) as *const u32).read_unaligned();
						v920 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v919);
						(((v920.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v923 = (((v874 as u64)) as *const u32).read_unaligned();
						v924 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v923);
						(((v924.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v927 = (((v874 as u64)) as *const u32).read_unaligned();
						v928 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v927);
						(((v928.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v931 = (((v874 as u64)) as *const u32).read_unaligned();
						v932 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v931);
						(((v932.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v935 = (((v874 as u64)) as *const u32).read_unaligned();
						v936 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v935);
						(((v936.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v939 = (((v874 as u64)) as *const u32).read_unaligned();
						v940 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v939);
						(((v940.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v943 = (((v874 as u64)) as *const u32).read_unaligned();
						v944 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v943);
						(((v944.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v947 = (((v874 as u64)) as *const u32).read_unaligned();
						v948 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v947);
						(((v948.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v951 = (((v874 as u64)) as *const u32).read_unaligned();
						v952 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v951);
						(((v952.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v955 = (((v874 as u64)) as *const u32).read_unaligned();
						v956 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v955);
						(((v956.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v959 = (((v874 as u64)) as *const u32).read_unaligned();
						v960 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v959);
						(((v960.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v963 = (((v874 as u64)) as *const u32).read_unaligned();
						v964 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v963);
						(((v964.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v967 = (((v874 as u64)) as *const u32).read_unaligned();
						v968 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v967);
						(((v968.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v971 = (((v874 as u64)) as *const u32).read_unaligned();
						v972 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v971);
						(((v972.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v975 = (((v874 as u64)) as *const u32).read_unaligned();
						v976 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v975);
						(((v976.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v979 = (((v874 as u64)) as *const u32).read_unaligned();
						v980 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v979);
						(((v980.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v983 = (((v874 as u64)) as *const u32).read_unaligned();
						v984 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v983);
						(((v984.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v987 = (((v874 as u64)) as *const u32).read_unaligned();
						v988 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v987);
						(((v988.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v991 = (((v874 as u64)) as *const u32).read_unaligned();
						v992 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v991);
						(((v992.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v995 = (((v874 as u64)) as *const u32).read_unaligned();
						v996 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v995);
						(((v996.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v999 = (((v874 as u64)) as *const u32).read_unaligned();
						v1000 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v999);
						(((v1000.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1003 = (((v874 as u64)) as *const u32).read_unaligned();
						v1004 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1003);
						v1005 = (((v874 as u64)) as *const u32).read_unaligned();
						v1006 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1005);
						v1008 = (((v1006.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1004, v1008);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1012 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1012.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1017 = v114.wrapping_add(40u64);
						v1018 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1019 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1018);
						(((v1019.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1022 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1023 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1022);
						(((v1023.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1026 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1027 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1026);
						(((v1027.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1030 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1031 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1030);
						(((v1031.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1034 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1035 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1034);
						(((v1035.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1038 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1039 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1038);
						(((v1039.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1042 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1043 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1042);
						(((v1043.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1046 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1047 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1046);
						(((v1047.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1050 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1051 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1050);
						(((v1051.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1054 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1055 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1054);
						(((v1055.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1058 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1059 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1058);
						(((v1059.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1062 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1063 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1062);
						(((v1063.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1066 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1067 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1066);
						(((v1067.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1070 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1071 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1070);
						(((v1071.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1074 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1075 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1074);
						(((v1075.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1078 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1079 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1078);
						(((v1079.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1082 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1083 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1082);
						(((v1083.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1086 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1087 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1086);
						(((v1087.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1090 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1091 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1090);
						(((v1091.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1094 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1095 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1094);
						(((v1095.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1098 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1099 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1098);
						(((v1099.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1102 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1103 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1102);
						(((v1103.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1106 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1107 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1106);
						(((v1107.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1110 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1111 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1110);
						(((v1111.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1114 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1115 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1114);
						(((v1115.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1118 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1119 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1118);
						(((v1119.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1122 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1123 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1122);
						(((v1123.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1126 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1127 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1126);
						(((v1127.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1130 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1131 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1130);
						(((v1131.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1134 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1135 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1134);
						(((v1135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1138 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1139 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1138);
						(((v1139.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1142 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1143 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1142);
						(((v1143.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1146 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1147 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1146);
						v1148 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1149 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1148);
						v1151 = (((v1149.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1147, v1151);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1155 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1155.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1160 = v114.wrapping_add(44u64);
						v1161 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1162 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1161);
						(((v1162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1165 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1166 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1165);
						(((v1166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1169 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1170 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1169);
						(((v1170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1173 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1174 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1173);
						(((v1174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1177 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1178 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1177);
						(((v1178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1181 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1182 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1181);
						(((v1182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1185 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1186 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1185);
						(((v1186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1189 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1190 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1189);
						(((v1190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1193 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1194 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1193);
						(((v1194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1197 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1198 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1197);
						(((v1198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1201 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1202 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1201);
						(((v1202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1205 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1206 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1205);
						(((v1206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1209 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1210 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1209);
						(((v1210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1213 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1214 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1213);
						(((v1214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1217 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1218 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1217);
						(((v1218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1221 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1222 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1221);
						(((v1222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1225 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1226 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1225);
						(((v1226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1229 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1230 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1229);
						(((v1230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1233 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1234 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1233);
						(((v1234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1237 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1238 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1237);
						(((v1238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1241 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1242 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1241);
						(((v1242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1245 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1246 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1245);
						(((v1246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1249 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1250 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1249);
						(((v1250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1253 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1254 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1253);
						(((v1254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1257 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1258 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1257);
						(((v1258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1261 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1262 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1261);
						(((v1262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1265 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1266 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1265);
						(((v1266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1269 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1270 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1269);
						(((v1270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1273 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1274 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1273);
						(((v1274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1277 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1278 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1277);
						(((v1278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1281 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1282 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1281);
						(((v1282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1285 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1286 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1285);
						(((v1286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1289 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1290 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1289);
						v1291 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1292 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1291);
						v1294 = (((v1292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1290, v1294);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1298 = (((v152 as u64)) as *const u32).read_unaligned();
				if ((((v1298.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1303 = v114.wrapping_add(48u64);
					v1304 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1305 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1304);
					(((v1305.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1308 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1309 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1308);
					(((v1309.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1312 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1313 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1312);
					(((v1313.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1316 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1317 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1316);
					(((v1317.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1320 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1321 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1320);
					(((v1321.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1324 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1325 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1324);
					(((v1325.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1328 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1329 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1328);
					(((v1329.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1332 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1333 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1332);
					(((v1333.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1336 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1337 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1336);
					(((v1337.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1340 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1341 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1340);
					(((v1341.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1344 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1345 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1344);
					(((v1345.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1348 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1349 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1348);
					(((v1349.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1352 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1353 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1352);
					(((v1353.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1356 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1357 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1356);
					(((v1357.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1360 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1361 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1360);
					(((v1361.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1364 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1365 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1364);
					(((v1365.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1368 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1369 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1368);
					(((v1369.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1372 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1373 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1372);
					(((v1373.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1376 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1377 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1376);
					(((v1377.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1380 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1381 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1380);
					(((v1381.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1384 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1385 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1384);
					(((v1385.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1388 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1389 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1388);
					(((v1389.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1392 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1393 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1392);
					(((v1393.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1396 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1397 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1396);
					(((v1397.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1400 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1401 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1400);
					(((v1401.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1404 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1405 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1404);
					(((v1405.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1408 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1409 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1408);
					(((v1409.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1412 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1413 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1412);
					(((v1413.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1416 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1417 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1416);
					(((v1417.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1420 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1421 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1420);
					(((v1421.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1424 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1425 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1424);
					(((v1425.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1428 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1429 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1428);
					(((v1429.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1432 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1433 = ifb8ac3a607b61b54(cx, fp.wrapping_add(20480), v149, v98, v1432);
					v1434 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1435 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v149, v105, v1434);
					v1437 = (((v1435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v149, v1433, v1437);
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

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16c893ba7f576cd7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v16: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v65: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b11: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = fla((fp as u64).wrapping_add(10240), 80);
						ib040caa8e18e59c3(cx, fp.wrapping_add(13824), v21, a0, v10);
						v28 = fla((fp as u64).wrapping_add(22528), 80);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22528), &v21, 80);
						cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v21, 80);
						v32 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v33 = bsl_r(v21, v32, v11);
						v34 = i6524b91261feb514(cx, fp.wrapping_add(13824), v21, splat64(a0 as u64), v25, a2);
						v35 = cne_r(v34, splat(4294967295u32 as u32));
						v36 = v35;
						v37 = and_r(v21, v36);
						v38 = any(&v37);
						if v38 {
							'b12: {
								v41 = i3f9646e749dfd10a(cx, fp.wrapping_add(23552), v37, a0, a1, v34);
								v42 = cne_r(v41, splat(4294967295u32 as u32));
								v43 = v42;
								v44 = and_r(v37, v43);
								v45 = any(&v44);
								if v45 {
									v56 = fla((fp as u64).wrapping_add(20224), 80);
									ib040caa8e18e59c3(cx, fp.wrapping_add(23552), v44, a0, v41);
									v58 = fla((fp as u64).wrapping_add(32256), 80);
									cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(32256), &v44, 80);
									v60 = idd446dea13a619b4(cx, fp.wrapping_add(23552), v44, splat64(a0 as u64), splat(a1 as u32), v41, v56, v34);
									v61 = bsl_r(v44, v60, v42);
									v64 = v61;
									break 'b12;
								} else {
									v64 = v42;
									break 'b12;
								}
							}
							v65 = bsl_r(v37, v64, v35);
							v48 = v65;
							break 'b11;
						} else {
							v48 = v35;
							break 'b11;
						}
					}
					v49 = v48;
					v50 = and_r(v21, v49);
					v51 = bsl_r(v50, v34, v12);
					v52 = orr_r(v13, v50);
					v53 = bic_r(v21, v52);
					v54 = bsl_r(v53, v33, v10);
					(v9, v10, v11, v12, v13) = (v53, v54, v33, v51, v52);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

