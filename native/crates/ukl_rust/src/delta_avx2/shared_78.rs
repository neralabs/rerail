//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `text_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie537fa9da36182d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<1>;
	let mut v11: R<1>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: u32;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v64: u32;
	let mut v166: u32;
	let mut v164: u32;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: u32;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v5, 92u32, a2);
							v41 = v101;
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v5, 34u32, a2);
															(v111, v112) = (v11, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v21);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v21);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v21);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v21);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v21);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, v21);
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v11, v144);
													break 'b28;
												} else {
													v41 = v112;
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v11, v148);
												break 'b30;
											} else {
												v41 = v116;
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v11, v152);
											break 'b29;
										} else {
											v41 = v120;
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v11, v156);
										break 'b31;
									} else {
										v41 = v124;
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = if82f60a4040899bf(cx, fp.wrapping_add(2560), v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v127, v159, a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = if any(&v127) { v166 } else { v128 };
									(v131, v132) = (v11, v167);
									break 'b32;
								} else {
									v41 = v128;
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = i7f194811dedf43b7(cx, fp.wrapping_add(2560), v131, 92u32, a2);
								v173 = if any(&v131) { v172 } else { v132 };
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = v55;
								break 'b3;
							}
						} else {
							v41 = v55;
							break 'b3;
						}
					} else {
						v41 = v55;
						break 'b3;
					}
				}
			} else {
				v41 = v55;
				break 'b3;
			}
		}
	}
	return v41;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie59e02245e7ad13b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v65: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v67: R<1>;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v69: R<1>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	'b4: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 7] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 7] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 7] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 7] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 7] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v56 = eor_r(splat(2654435769u32 as u32), a9);
			(v62, v63, v64) = (v1, 0u32, v56);
			'l3: loop {
				'b9: {
					v65 = any(&v62);
					if v65 {
						v74 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
						v75 = ieba789170b9cdd3d(cx, fp.wrapping_add(11776), v62, a1, a8);
						v76 = v75;
						v77 = bic_r(v62, v76);
						v81 = clt_r(splat(v63 as u32), sub_r(v74, bsl_r(v77, splat(0u32 as u32), splat(1u32 as u32))));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							'b12: {
								v86 = fla((fp as u64).wrapping_add(20224), 296);
								v87 = (l64(a0)[first(&v82) & 7] as u64);
								v89 = eq64(a0, splat64(v87 as u64));
								v90 = bic_r(v82, v89);
								v91 = (l64(a1)[first(&v82) & 7] as u64);
								v93 = eq64(a1, splat64(v91 as u64));
								v94 = bic_r(v82, v93);
								v95 = orr_r(v90, v94);
								v96 = (l64(a2)[first(&v82) & 7] as u64);
								v98 = eq64(a2, splat64(v96 as u64));
								v99 = bic_r(v82, v98);
								v100 = orr_r(v95, v99);
								v101 = (l64(a3)[first(&v82) & 7] as u64);
								v103 = eq64(a3, splat64(v101 as u64));
								v104 = bic_r(v82, v103);
								v105 = orr_r(v100, v104);
								v106 = (l64(a4)[first(&v82) & 7] as u64);
								v108 = eq64(a4, splat64(v106 as u64));
								v109 = bic_r(v82, v108);
								v110 = orr_r(v105, v109);
								v111 = (l64(a5)[first(&v82) & 7] as u64);
								v113 = eq64(a5, splat64(v111 as u64));
								v114 = bic_r(v82, v113);
								v115 = orr_r(v110, v114);
								v116 = (l64(a6)[first(&v82) & 7] as u64);
								v118 = eq64(a6, splat64(v116 as u64));
								v119 = bic_r(v82, v118);
								v120 = orr_r(v115, v119);
								v121 = any(&v120);
								if v121 {
									v124 = (fp as u64).wrapping_add(20224);
									v125 = (fp as u64).wrapping_add(57856);
									i9a65f384a09a7f93(cx, fp.wrapping_add(30208), v82, a0, a1, a2, a3, a4, a5, a6, v124.wrapping_sub(v125));
									break 'b12;
								} else {
									v129 = (fp as u64).wrapping_add(20224);
									v130 = (fp as u64).wrapping_add(57856);
									i034482c08bcce23d(cx, fp.wrapping_add(30208), v82, v87, v91, v96, v101, v106, v111, v116, v129.wrapping_sub(v130));
									break 'b12;
								}
							}
							v138 = i6086090d394f9930(cx, fp.wrapping_add(30208), v82, v86, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v63))) as u32)));
							v139 = v138;
							v143 = bsl_r(v82, mul_r(eor_r(v64, (lo::<1, 2>(v139))), splat(2246822519u32 as u32)), v64);
							v148 = bsl_r(v82, mul_r(eor_r(v143, (lo::<1, 2>(shr64(v139, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v64);
							if v83 {
								v150 = v63.wrapping_add(1u32);
								(v62, v63, v64) = (v82, v150, v148);
								continue 'l3;
							} else {
								v67 = v148;
								break 'b9;
							}
						} else {
							v67 = v64;
							break 'b9;
						}
					} else {
						v67 = v64;
						break 'b9;
					}
				}
				v69 = eor_r(v67, R([{ let r = 0usize; vshlq_u32(v67.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
				v60 = v69;
				break 'b4;
			}
		} else {
			v58 = ie66c98f1dc85310a(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9);
			v60 = v58;
			break 'b4;
		}
	}
	return v60;
}

/// `po_group_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5c4db75fe971b2d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v28: R<2>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v246: u64;
	let mut v51: R<2>;
	let mut v247: u64;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v244: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v199: R<2>;
	let mut v248: u64;
	let mut v201: R<2>;
	let mut v249: u64;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i4f285b5e2ed3700e(cx, fp.wrapping_add(16896), v4, a0, a1, a2);
		v17 = ia7b8100b692291d7(cx, fp.wrapping_add(16896), v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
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
								v49 = fla((fp as u64).wrapping_add(13312), 4);
								v246 = (fp as u64).wrapping_add(13312);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v51 = fla((fp as u64).wrapping_add(13568), 4);
								v247 = (fp as u64).wrapping_add(13568);
								{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v45, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v53 = fla((fp as u64).wrapping_add(13824), 4);
								{ let p = ((fp as u64).wrapping_add(13824)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v45.0[r], v.0[r], o)); } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = ieff462177e0ccd78(cx, fp.wrapping_add(16896), v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 1])), v60);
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
									v76 = ia7b8100b692291d7(cx, fp.wrapping_add(16896), v73, a0, a1, splat(v31 as u32));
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
									v85 = i220a849bbb286dfd(cx, fp.wrapping_add(16896), v82, a0, a1, splat(v31 as u32), v246, v247);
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
									v97 = i0e28cc999b01852b(cx, fp.wrapping_add(16896), v94, a0, a1, splat(v31 as u32), v25, v53);
									v98 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13824)) as *const u32).add(8 * r)) }]);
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
															v136 = fla((fp as u64).wrapping_add(14592), 8);
															{ let o = ld64n((fp as u64).wrapping_add(14592) as u64); st64n((fp as u64).wrapping_add(14592) as u64, bsl_w(v132, splat64((0i64 as i64) as u64), o)); }
															v138 = if6eb9dcf8696f13b(cx, fp.wrapping_add(16896), v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((fp as u64).wrapping_add(14592) as u64);
																v146 = i6b2a276b60054545(cx, fp.wrapping_add(16896), v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 1])), v139);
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
																v156 = ld64n((fp as u64).wrapping_add(14592) as u64);
																v157 = ib0b08de0800b80ff(cx, fp.wrapping_add(16896), v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 1])), v151);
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
												v172 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v178 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = i0e28cc999b01852b(cx, fp.wrapping_add(16896), v185, a0, a1, splat(v31 as u32), a3, v53);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((fp as u64).wrapping_add(14848), 4);
														v248 = (fp as u64).wrapping_add(14848);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v201 = fla((fp as u64).wrapping_add(15104), 4);
														v249 = (fp as u64).wrapping_add(15104);
														{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v195, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
														v203 = fla((fp as u64).wrapping_add(15360), 8);
														{ let o = ld64n((fp as u64).wrapping_add(15360) as u64); st64n((fp as u64).wrapping_add(15360) as u64, bsl_w(v195, splat64(0u64 as u64), o)); }
														v205 = i4f285b5e2ed3700e(cx, fp.wrapping_add(16896), v195, a0, a1, splat(v31 as u32));
														v206 = i5751fe95cb6ed622(cx, fp.wrapping_add(16896), v195, v205, v189, v248);
														v207 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														v208 = i27d7adf8b37408c2(cx, fp.wrapping_add(16896), v195, a0, v179, v206, v207, v203);
														v209 = i790850b12d86e07b(cx, fp.wrapping_add(16896), v195, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
														v210 = i66744b85479b5583(cx, fp.wrapping_add(16896), v195, a0, a1, splat(v31 as u32), v179, v189, v209, v249);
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
							v234 = ic41a12a74b98ba04(cx, fp.wrapping_add(16896), v229, v39, 65536u64);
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

/// `wv_xtrace`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie61bb4e9a603eca2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v30: i64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v60: u64;
	let mut v61: i64;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v69: u32;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: i64;
	let mut v132: u32;
	let mut v139: u32;
	let mut v140: i32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v155: i32;
	let mut v152: i32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v173: i64;
	let mut v176: u32;
	let mut v192: R<1>;
	let mut v193: i32;
	let mut v194: u32;
	let mut v195: i64;
	let mut v187: u32;
	let mut v196: bool;
	let mut v205: u32;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v202: i32;
	let mut v203: u32;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v30 = 0i64;
		v32 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v39 = (a2 & 255u32);
		v41 = (a2.wrapping_shr(16u32 as u32) & 255u32);
		v43 = (a2.wrapping_shr(8u32 as u32) & 255u32);
		if ((v43 == 253u32)) {
			v46 = 4u32.wrapping_add(v39);
			v48 = (((v34.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v55 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v48.wrapping_mul(a1).wrapping_add(v46))) as u64))) as u64)) as *const u32).read_unaligned();
			v60 = (((v32.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v55)) as u64))) as u64)) as *const u64).read_unaligned();
			v61 = (v60 as i64);
			v65 = splat64(v61 as u64);
			break 'b3;
		} else {
			if ((v43 == 252u32)) {
				v67 = 4u32.wrapping_add(v39);
				v69 = (((v34.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v76 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(a1).wrapping_add(v67))) as u64))) as u64)) as *const u32).read_unaligned();
				v77 = (v76 as i64);
				v65 = splat64(v77 as u64);
				break 'b3;
			} else {
				'b8: {
					v79 = v34.wrapping_add(324u64);
					v80 = (((v79 as u64)) as *const u32).read_unaligned();
					v87 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v80.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v88 = ib8dde2d0a5320b40(cx, fp.wrapping_add(12800), v3, v36, v87, v39);
					v92 = (((v36.wrapping_add(((v88.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v93 = i13287178e88f596d(cx, fp.wrapping_add(12800), v3, v38, v92);
					v96 = v36.wrapping_add(((v88.wrapping_add(12u32) as u64)));
					v97 = (((v96 as u64)) as *const u32).read_unaligned();
					if ((((v97.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v103 = ieac98bca97f27fe0(cx, fp.wrapping_add(12800), v3, v38, a0.wrapping_add(200u64), v93);
						v106 = v103;
						break 'b8;
					} else {
						v106 = 4294967295u32;
						break 'b8;
					}
				}
				if ((v106 != 4294967295u32)) {
					v109 = a0.wrapping_add(200u64);
					v110 = (fp as u64).wrapping_add(18432);
					core::ptr::copy((v109 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
					v112 = (((v110 as u64)) as *const u64).read_unaligned();
					v113 = (fp as u64).wrapping_add(18464);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v119 = (((v112.wrapping_add((((v114.wrapping_add(v106) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = i3da52405010071fc(cx, fp.wrapping_add(20992), v3, a0, v119);
					v121 = 4u32.wrapping_add(v39);
					v122 = (((v79 as u64)) as *const u32).read_unaligned();
					v129 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v122.wrapping_mul(a1).wrapping_add(v121))) as u64))) as u64)) as *const u32).read_unaligned();
					v130 = i55d2704a3a1bac32(cx, fp.wrapping_add(12800), v3, v120, v129, v41);
					v65 = splat64(v130 as u64);
					break 'b3;
				} else {
					'b15: {
						v132 = (((v79 as u64)) as *const u32).read_unaligned();
						v139 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v132.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v140 = (v139 as i32);
						v141 = (((v96 as u64)) as *const u32).read_unaligned();
						if ((((v141.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v146 = (((v96 as u64)) as *const u32).read_unaligned();
							if ((((v146.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
								v152 = v140.wrapping_neg();
								v155 = v152;
								break 'b15;
							} else {
								v155 = v140;
								break 'b15;
							}
						} else {
							v155 = v140;
							break 'b15;
						}
					}
					'b20: {
						v156 = 4u32.wrapping_add(v39);
						v157 = (((v79 as u64)) as *const u32).read_unaligned();
						v164 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v157.wrapping_mul(a1).wrapping_add(v156))) as u64))) as u64)) as *const u32).read_unaligned();
						v165 = a0.wrapping_add(200u64);
						v166 = icf403a0db325eb28(cx, fp.wrapping_add(12800), v3, v38, v165, v93);
						if ((((v164 & 2147483648u32)) != 0u32)) {
							if ((v166 != 4294967295u32)) {
								v173 = id628a5fc86115655(cx, fp.wrapping_add(12800), v3, a0, v165, v166, v164, v41);
								v65 = splat64(v173 as u64);
								break 'b3;
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					}
					'b25: {
						v176 = (((v96 as u64)) as *const u32).read_unaligned();
						if ((((v176 & 536870912u32)) != 0u32)) {
							if ((((v164 & 1073741824u32)) != 0u32)) {
								v187 = (((v36.wrapping_add(((v88.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 == v187.wrapping_sub(1u32))) {
									(v192, v193, v194, v195) = (v14, v155, v164, (0i64 as i64));
									break 'b25;
								} else {
									if ((v164 == 2147483647u32)) {
										(v192, v193, v194, v195) = (v14, v155, v164, (0i64 as i64));
										break 'b25;
									} else {
										v202 = v155.wrapping_neg();
										v203 = (v164 & 1073741823u32);
										(v192, v193, v194, v195) = (v3, v202, v203, v30);
										break 'b25;
									}
								}
							} else {
								(v192, v193, v194, v195) = (v3, v155, v164, v30);
								break 'b25;
							}
						} else {
							(v192, v193, v194, v195) = (v3, v155, v164, v30);
							break 'b25;
						}
					}
					v196 = any(&v192);
					if v196 {
						v205 = (((v96 as u64)) as *const u32).read_unaligned();
						v208 = i158c116a1e4af906(cx, fp.wrapping_add(12800), v192, a0, splat(a1 as u32), v93, ((v205.wrapping_shr(8u32 as u32) & 255u32)), v193);
						v209 = ia32723673b74cac6(cx, fp.wrapping_add(12800), v192, a0, v38, v93, v208, v194, v41);
						v210 = bsl_w(v192, v209, splat64(v195 as u64));
						v65 = v210;
						break 'b3;
					} else {
						v65 = splat64(v195 as u64);
						break 'b3;
					}
				}
			}
		}
	}
	return v65;
}

/// `wv_xcount`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie63be9ed641e3748(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = i18db917f2c8b1d41(cx, fp.wrapping_add(11264), v1, a0, a1, a2);
		v18 = cne_r(v17, splat(0u32 as u32));
		v21 = and_r(v18, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a2, splat(24u32 as u32));
			v28 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v22, v25), 1);
			ibafb630fb91e1dd8(cx, fp.wrapping_add(11264), v22, v14, a1, a3, a4, splat((1i64 as i32) as u32), v28, v17);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v32 = v18;
	v33 = bic_r(v1, v32);
	return bsl_r(v33, splat(0u32 as u32), splat(1u32 as u32));
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66c98f1dc85310a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v27: R<1>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v70: u32;
	v1 = k;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24) = (v1, 0u32, v20);
	'l1: loop {
		'b6: {
			v25 = any(&v22);
			if v25 {
				v31 = add_r(a8, splat(8u32 as u32));
				v34 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v31), 1);
				v35 = i73febd2a303ef46e(cx, fp.wrapping_add(11776), v22, a1, a8);
				v36 = v35;
				v37 = bic_r(v22, v36);
				v41 = clt_r(splat(v23 as u32), sub_r(v34, bsl_r(v37, splat(0u32 as u32), splat(1u32 as u32))));
				v42 = and_r(v22, v41);
				v43 = any(&v42);
				if v43 {
					v46 = (fp as u64).wrapping_add(20224);
					v47 = (fp as u64).wrapping_add(57856);
					i034482c08bcce23d(cx, fp.wrapping_add(30208), v42, a0, a1, a2, a3, a4, a5, a6, v46.wrapping_sub(v47));
					v50 = fla((fp as u64).wrapping_add(20224), 296);
					v51 = (l64(v50)[first(&v42) & 7] as u64);
					core::ptr::copy((v51 as u64) as *const u8, (v46 as u64) as *mut u8, 296);
					v57 = ib89a9cfaa4d50177(cx, fp.wrapping_add(30208), v42, v46, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)));
					v58 = v57;
					v62 = bsl_r(v42, mul_r(eor_r(v24, (lo::<1, 2>(v58))), splat(2246822519u32 as u32)), v24);
					v67 = bsl_r(v42, mul_r(eor_r(v62, (lo::<1, 2>(shr64(v58, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v24);
					if v43 {
						v70 = v23.wrapping_add(1u32);
						(v22, v23, v24) = (v42, v70, v67);
						continue 'l1;
					} else {
						v27 = v67;
						break 'b6;
					}
				} else {
					v27 = v24;
					break 'b6;
				}
			} else {
				v27 = v24;
				break 'b6;
			}
		}
		return eor_r(v27, R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `wv_run_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie67e24ea00832ad8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: u64, a6: u32, a7: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v60: R<1>;
	let mut v51: R<2>;
	let mut v193: u64;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v127: R<1>;
	let mut v112: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v141: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v152: R<2>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	'b3: {
		v3 = k;
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v29 = a0.wrapping_add(200u64);
		v30 = (fp as u64).wrapping_add(14336);
		core::ptr::copy((v29 as u64) as *const u8, (v30 as u64) as *mut u8, 56);
		v32 = (fp as u64).wrapping_add(14388);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 2u32);
		if v34 {
			v36 = (fp as u64).wrapping_add(14380);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			v38 = (v37 == 1u32);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v34;
			break 'b3;
		}
	}
	'b6: {
		if v41 {
			v43 = (fp as u64).wrapping_add(14376);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (v44 != 0u32);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v41;
			break 'b6;
		}
	}
	'b9: {
		if v48 {
			v60 = splat(a7 as u32);
			break 'b9;
		} else {
			v51 = fla((fp as u64).wrapping_add(11264), 4);
			v193 = (fp as u64).wrapping_add(11264);
			{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v53 = i748570b9d6e2eabe(cx, fp.wrapping_add(14336), v3, splat64(a0 as u64), a1, a2, a3, v193);
			v55 = ceq_r(v53, splat(4294967295u32 as u32));
			v56 = and_r(v3, v55);
			v57 = bic_r(v3, v56);
			v58 = any(&v57);
			if v58 {
				v62 = (fp as u64).wrapping_add(19968);
				core::ptr::copy((v29 as u64) as *const u8, (v62 as u64) as *mut u8, 56);
				v64 = (((v62 as u64)) as *const u64).read_unaligned();
				v65 = (fp as u64).wrapping_add(20000);
				v66 = (((v65 as u64)) as *const u32).read_unaligned();
				v67 = add_r(splat(v66 as u32), a3);
				v71 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v64 as u64))) as *const u32, v67.0[r], v57.0[r]) }]);
				v72 = i6c2029adf23c09f0(cx, fp.wrapping_add(22528), v57, a0, v71);
				v74 = lda_u32(add64(v72, splat64(344u64 as u64)), v57);
				v75 = sub_r(v74, splat(1u32 as u32));
				v76 = i103b8b3bce299b15(cx, fp.wrapping_add(14336), v57, a0);
				v79 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v57, v53), 1);
				(v82, v83, v84, v85, v86) = (v57, v79, v56, splat(a7 as u32), splat(a7 as u32));
				'l12: loop {
					'b17: {
						v87 = any(&v82);
						if v87 {
							v96 = cne_r(v83, splat(0u32 as u32));
							v97 = and_r(v82, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = sub_r(v83, splat(1u32 as u32));
									v102 = i160da8e88f626348(cx, fp.wrapping_add(14336), v97, splat64(a0 as u64), a1, a2, v72, v101);
									v103 = v102;
									v104 = and_r(v97, v103);
									v105 = any(&v104);
									if v105 {
										if ((v76 != 0u64)) {
											{ let b = bits(&v104); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v76.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v112 = lda_u64(add64(v72, splat64(600u64 as u64)), v97);
									v118 = lda_u32(add64(v72, add64(v112, mul64(splat64(4u64 as u64), cat_w(v101, R([vdupq_n_u32(0); 1]))))), v97);
									v120 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v118.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v121 = and_r(v97, v120);
									v122 = bic_r(v97, v121);
									v123 = bic_r(v122, v84);
									v124 = any(&v123);
									if v124 {
										'b28: {
											core::ptr::copy((v29 as u64) as *const u8, (v30 as u64) as *mut u8, 56);
											v131 = (((v32 as u64)) as *const u32).read_unaligned();
											v132 = (v131 == 4u32);
											if v132 {
												v141 = (fp as u64).wrapping_add(14380);
												v142 = (((v141 as u64)) as *const u32).read_unaligned();
												v144 = bsl_r(v123, splat(if ((v142 == 1u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
												v147 = v144;
												break 'b28;
											} else {
												v147 = splat(if v132 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v148 = v147;
											v149 = and_r(v123, v148);
											v150 = any(&v149);
											if v150 {
												v152 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(14336), v149, v72, v101, v75);
												v155 = bsl_r(v149, lt64s(splat64(((v28 as i64)) as u64), v152), v147);
												v158 = v155;
												break 'b33;
											} else {
												v158 = v147;
												break 'b33;
											}
										}
										v159 = v158;
										v160 = and_r(v123, v159);
										v161 = orr_r(v121, v160);
										v162 = bic_r(v123, v161);
										v163 = bic_r(v162, v84);
										v164 = any(&v163);
										if v164 {
											v166 = i6c592c32a5f729ce(cx, fp.wrapping_add(14336), v163, splat64(a0 as u64), a1, a2, v72, v101);
											v168 = ceq_r(v166, R([vdupq_n_u32(0); 1]));
											v169 = and_r(v163, v168);
											v170 = orr_r(v161, v169);
											v171 = bic_r(v163, v170);
											v172 = bic_r(v171, v84);
											v173 = any(&v172);
											if v173 {
												v177 = ie26a479735c171ba(cx, fp.wrapping_add(14336), v172, a0, a1, a2, orr_r(v101, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v85);
												v178 = bsl_r(v172, v177, v85);
												if a4 {
													v181 = bsl_r(v172, v177, v86);
													v182 = orr_r(v84, v172);
													(v135, v136, v137) = (v182, v178, v181);
													break 'b27;
												} else {
													(v135, v136, v137) = (v84, v178, v86);
													break 'b27;
												}
											} else {
												(v135, v136, v137) = (v84, v85, v86);
												break 'b27;
											}
										} else {
											(v135, v136, v137) = (v84, v85, v86);
											break 'b27;
										}
									} else {
										(v135, v136, v137) = (v84, v85, v86);
										break 'b27;
									}
								}
								v138 = bic_r(v97, v135);
								v139 = any(&v138);
								if v139 {
									v185 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v187 = add_r(v185, mul_r(splat(4u32 as u32), v101));
									v190 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v138, v187), 1);
									(v82, v83, v84, v85, v86) = (v138, v190, v135, v136, v137);
									continue 'l12;
								} else {
									(v89, v90, v91) = (v135, v136, v137);
									break 'b17;
								}
							} else {
								(v89, v90, v91) = (v84, v85, v86);
								break 'b17;
							}
						} else {
							(v89, v90, v91) = (v84, v85, v86);
							break 'b17;
						}
					}
					v92 = bic_r(v57, v89);
					v93 = bsl_r(v92, v90, v91);
					v60 = v93;
					break 'b9;
				}
			} else {
				v60 = splat(a7 as u32);
				break 'b9;
			}
		}
	}
	return v60;
}

/// `wv_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6df6516aec065d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v86: R<1>;
	let mut v77: R<1>;
	let mut v84: R<1>;
	let mut v89: u32;
	v2 = k;
	v17 = (l64(a0)[first(&v2) & 7] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a2)[first(&v2) & 7] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add64(a0, splat64(324u64 as u64));
		v29 = lda_u32(v28, v2);
		v31 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
		v35 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a3), splat(0u32 as u32))));
		(v39, v40) = (v2, 0u32);
		'l3: loop {
			'b8: {
				v41 = any(&v39);
				if v41 {
					v64 = clt_r(splat(v40 as u32), v29);
					v65 = and_r(v39, v64);
					v66 = any(&v65);
					if v66 {
						'b13: {
							v72 = add64(a2, cat_w(add_r(v35, splat(4u32.wrapping_mul(v40) as u32)), R([vdupq_n_u32(0); 1])));
							if ((v40 == 3u32)) {
								v86 = splat(0u32 as u32);
								break 'b13;
							} else {
								v77 = lda_u32(v28, v65);
								v84 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, a1), splat(v40 as u32)))), R([vdupq_n_u32(0); 1]))), v65);
								v86 = v84;
								break 'b13;
							}
						}
						sta_u32(v72, v65, v86);
						if v66 {
							v89 = v40.wrapping_add(1u32);
							(v39, v40) = (v65, v89);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add64(a2, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
			v46 = lda_u32(v28, v2);
			v53 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			sta_u32_o(v45, v2, mul_r(v53, a4));
			v59 = cne_r(a5, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = any(&v60);
			if v61 {
				sta_u32_o(add64(a2, cat_w(add_r(v35, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 1]))), v60, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		if4936e2f2b7024c4(cx, fp.wrapping_add(0), v2, v17, a1, v21, a3, a4, a5, a6);
		return ;
	}
}

/// `xctx`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6f33e72848d5d5b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64) {
	let mut v2: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v2 = k;
	v19 = lda_u64(a0, v2);
	v21 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	v23 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v2);
	v26 = sub_r(v25, splat(1u32 as u32));
	v28 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	v29 = lda_u32(a1, v2);
	v31 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
	v32 = add_r(v31, splat(112u32 as u32));
	v35 = cat_w(and_r(v32, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v38 = lda_u32_o(add64(a2, cat_w(v32, R([vdupq_n_u32(0); 1]))), v2);
	v42 = lo::<1, 2>(add64(v35, mul64(sx64(v38), splat64((8i64 as i64) as u64))));
	v43 = fla((fp as u64).wrapping_add(12800), 288);
	v44 = add64(v43, splat64(40u64 as u64));
	v45 = add64(a1, splat64(40u64 as u64));
	cpy(at((fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 288), l64(v45), &v2, 248);
	v47 = fla((fp as u64).wrapping_add(22016), 288);
	v48 = add64(splat64(a3 as u64), v47);
	cpy(at((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(40u64), iota(0), 288), l64(v45), &v2, 248);
	stj_u64(v2, v19, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v21, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v23, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v28, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v29, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v42, |j| (((fp as u64).wrapping_add(22016).wrapping_add((a3 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `clif_f16_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie71f750a7040a1c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32_o(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))) }]), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i6c8307ce4e80357b(cx, fp.wrapping_add(0), v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `ord_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie74b8ef7ec80ece0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v34: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v57: R<1>;
	let mut v62: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v66: R<1>;
	v0 = k;
	v10 = a4.wrapping_mul(16u32);
	v12 = mul_r(({ let w0 = words1(a5); let w1 = words1(splat(v10 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), splat(v10 as u32));
	v14 = mul_r(({ let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), splat(a4 as u32));
	v16 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
	v21 = add_r(v12, sub_r(a5, v14));
	v24 = clt_r(sub_r(splat(a3 as u32), v12), splat(v10 as u32));
	v25 = bic_r(v0, v24);
	v27 = bsl_r(v25, add_r(v12, splat(v10 as u32)), splat(a3 as u32));
	(v29, v30, v31) = (v0, v12, v21);
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v37 = clt_r(v30, v27);
				v38 = and_r(v29, v37);
				v39 = any(&v38);
				if v39 {
					'b10: {
						v43 = ceq_r(v30, v14);
						v44 = and_r(v38, v43);
						v45 = bic_r(v38, v44);
						v46 = any(&v45);
						if v46 {
							v51 = clt_r(sub_r(v27, v30), splat(a4 as u32));
							v52 = bic_r(v45, v51);
							v54 = bsl_r(v52, add_r(v30, splat(a4 as u32)), v27);
							(v59, v60, v61) = (v45, v30, v54);
							'l9: loop {
								'b17: {
									v62 = any(&v59);
									if v62 {
										v69 = clt_r(v60, v61);
										v70 = and_r(v59, v69);
										v71 = any(&v70);
										if v71 {
											v76 = add_r(v60, R([{ let r = 0usize; vshlq_u32(sub_r(v61, v60).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v70, v78), 1);
											v82 = i41e8b499d7d34073(cx, fp.wrapping_add(7680), v70, a0, v81, v19);
											v83 = v82;
											v84 = and_r(v70, v83);
											v85 = bic_r(v70, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v60);
											v88 = bsl_r(v85, v76, v61);
											(v59, v60, v61) = (v70, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v66 = bsl_r(v45, add_r(v31, sub_r(v60, v30)), v31);
								v57 = v66;
								break 'b10;
							}
						} else {
							v57 = v31;
							break 'b10;
						}
					}
					if v39 {
						v91 = add_r(v30, splat(a4 as u32));
						(v29, v30, v31) = (v38, v91, v57);
						continue 'l1;
					} else {
						v34 = v57;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		return v34;
	}
}

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie767b09b74f8d6d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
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
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v16: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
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
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = (fp as u64).wrapping_add(7680);
						v27 = (fp as u64).wrapping_add(22528);
						ib98c7d81f1ec0611(cx, fp.wrapping_add(13824), v21, a0, v10, v26.wrapping_sub(v27));
						v31 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v32 = bsl_r(v21, v31, v11);
						v33 = ife995cd44d2e7780(cx, fp.wrapping_add(13824), v21, splat64(a0 as u64), v25, a2);
						v34 = cne_r(v33, splat(4294967295u32 as u32));
						v35 = v34;
						v36 = and_r(v21, v35);
						v37 = any(&v36);
						if v37 {
							v40 = i3d1ab8c7428898a4(cx, fp.wrapping_add(13824), v36, a0, a1, v33);
							v41 = bsl_r(v36, v40, v34);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v34;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = and_r(v21, v45);
					v47 = bsl_r(v46, v33, v12);
					v48 = orr_r(v13, v46);
					v49 = bic_r(v21, v48);
					v50 = bsl_r(v49, v32, v10);
					(v9, v10, v11, v12, v13) = (v49, v50, v32, v47, v48);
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

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie779435d4b3fa457(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7f57aa4067097db(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie7f8dc7f2b4faf89(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	v0 = k;
	v5 = ie054838f5599d5bb(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	i522ea891fb5239d6(cx, fp.wrapping_add(9728), v0, a0, v5, v6.wrapping_sub(v7));
	v10 = fla((fp as u64).wrapping_add(6400), 80);
	v11 = (l64(v10)[first(&v0) & 7] as u64);
	core::ptr::copy((v11 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v13 = ifd75b0ce721c9d27(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v13;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie80b6d39c29f9bc4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	v3 = k;
	v17 = add64(a2, splat64(24u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = { let w0 = words1(a3); let w1 = words1(v18); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = ia4e0d2f3ca153a14(cx, fp.wrapping_add(18944), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R([{ let r = 0usize; vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(40u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = ic7a1fb797838d722(cx, fp.wrapping_add(18944), v3, v32, v33, v22, ({ let w0 = words1(a3); let w1 = words1(v34); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }));
			v37 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(18944), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
			v45 = i18911868ed64d2d2(cx, fp.wrapping_add(18944), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<1, 2>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1])))); let xs = words1(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<1, 2>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `delta_tab`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82a053b5536d1d7(cx: &Cx, fp: *mut u8, k: R<1>, a22: u64) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let mut v0: R<1>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	v0 = k;
	v26 = (fp as u64).wrapping_add(5632);
	v27 = v26.wrapping_add(8u64);
	v28 = (fp as u64).wrapping_add(11264);
	v29 = (fp as u64).wrapping_add(33280);
	ie1db0ccd38efa220(cx, fp.wrapping_add(22528), v0, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	v33 = (fp as u64).wrapping_add(16896);
	v34 = a22.wrapping_add(v33);
	v35 = v34.wrapping_add(8u64);
	core::ptr::copy((v28 as u64) as *const u8, (v35 as u64) as *mut u8, 168);
	(((v34.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `rr_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie84e7cbcac718961(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: u64) {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 184);
	stj_u64(v1, add64(a0, a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 184)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 184);
	stj_u64(v1, add64(a2, a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 184)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 184);
	stj_u64(v1, a5, |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 184)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 184);
	stj_u64(v1, a6, |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 184)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 184)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 184);
	i7692c9ded6f29afa(cx, fp.wrapping_add(13824), v1, v25, a4, add64(v11, splat64(40u64 as u64)));
	v28 = fla((fp as u64).wrapping_add(7680), 184);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 184);
	return ;
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie85ba9b2b9104cdf(cx: Cx) {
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
	i0a2f6589e7e7ee47(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie87627a6b30b2089(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	v19 = (fp as u64).wrapping_add(26112);
	i12390aa907de7a8b(cx, fp.wrapping_add(16384), v4, a0, v18.wrapping_sub(v19));
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	if8623cc204460d79(cx, fp.wrapping_add(16384), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(7936);
	v30 = (fp as u64).wrapping_add(33792);
	ia9e484bd86d2cbdb(cx, fp.wrapping_add(16384), v4, a0, a1, v29.wrapping_sub(v30));
	v33 = i2764854be46f575a(cx, fp.wrapping_add(16384), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	if8623cc204460d79(cx, fp.wrapping_add(16384), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	if8623cc204460d79(cx, fp.wrapping_add(16384), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie899a2b9ed4755a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v101: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v102: u64;
	let mut v68: R<2>;
	let mut v103: u64;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i2a8758219f01828e(cx, fp.wrapping_add(9216), v34, a0, a3, a4, v31);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				'b12: {
					if v47 {
						v51 = 0u32;
						'l11: loop {
							v52 = fla((fp as u64).wrapping_add(7168), 4);
							v54 = ((v51 as u64)).wrapping_mul(8u64);
							v101 = v54.wrapping_shl(5u64 as u32);
							v55 = add64(v52, splat64(v101 as u64));
							v57 = i2a8758219f01828e(cx, fp.wrapping_add(9216), v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let v: R<2> = v57; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v46, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v46, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
							if v47 {
								v80 = v51.wrapping_add(1u32);
								if v47 {
									if ((v80 < 4u32)) {
										v51 = v80;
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
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 4);
				v102 = (fp as u64).wrapping_add(7168);
				v68 = fla((fp as u64).wrapping_add(8192), 4);
				v103 = (fp as u64).wrapping_add(8192);
				v69 = i60e4abae1200018a(cx, fp.wrapping_add(9216), v46, a0, v66, v102, v103);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v89 = i1a9b9e697edaab4d(cx, fp.wrapping_add(9216), v75, a0, v88);
					v90 = fla((fp as u64).wrapping_add(8320), 4);
					v91 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 1])), v73);
					v39 = v97;
					break 'b5;
				} else {
					v39 = v73;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i51703446e5a1ccb5(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_sort_entering`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9025f2433f7c13d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v41: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v104: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v106: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v160: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v224: R<2>;
	let mut v229: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v18, v19, v20, v21, v22) = (v4, a1, v10, splat(1u32 as u32), splat(v14 as u32));
	'l1: loop {
		v23 = any(&v18);
		if v23 {
			v26 = cne_r(v19, splat(0u32 as u32));
			v27 = and_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				(v33, v34, v35, v36, v37, v38) = (v27, v19, splat(0u32 as u32), v22, splat(0u32 as u32), splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v39 = any(&v33);
						if v39 {
							v68 = cne_r(v34, splat(0u32 as u32));
							v69 = and_r(v33, v68);
							v70 = any(&v69);
							if v70 {
								v74 = bsl_r(v69, add_r(v35, splat(1u32 as u32)), v35);
								(v77, v78, v79) = (v69, splat(0u32 as u32), v34);
								'l12: loop {
									'b17: {
										v80 = any(&v77);
										if v80 {
											v82 = clt_r(v78, v21);
											v85 = and_r(v82, cne_r(v79, splat(0u32 as u32)));
											v86 = and_r(v77, v85);
											v87 = any(&v86);
											if v87 {
												v91 = bsl_r(v86, add_r(v78, splat(1u32 as u32)), v78);
												v92 = i9d950ad87cdac007(cx, fp.wrapping_add(4096), v86, a0, v79, a2);
												v93 = bsl_r(v86, v92, v79);
												(v77, v78, v79) = (v86, v91, v93);
												continue 'l12;
											} else {
												(v96, v97, v98, v99, v100, v101, v102, v103) = (v69, v78, v21, v79, v34, v36, v37, v38);
												break 'b17;
											}
										} else {
											(v96, v97, v98, v99, v100, v101, v102, v103) = (v69, v78, v21, v79, v34, v36, v37, v38);
											break 'b17;
										}
									}
									'l17: loop {
										'b22: {
											v104 = any(&v96);
											if v104 {
												v108 = cgt_r(v97, splat(0u32 as u32));
												v109 = cgt_r(v98, splat(0u32 as u32));
												v113 = orr_r(v108, and_r(v109, cne_r(v99, splat(0u32 as u32))));
												v114 = and_r(v96, v113);
												v115 = any(&v114);
												if v115 {
													'b27: {
														v118 = v108;
														v119 = and_r(v114, v118);
														v120 = any(&v119);
														if v120 {
															'b28: {
																v123 = ceq_r(v98, splat(0u32 as u32));
																v125 = orr_r(v123, ceq_r(v99, splat(0u32 as u32)));
																v126 = v125;
																v127 = bic_r(v119, v126);
																v128 = any(&v127);
																if v128 {
																	v137 = sub_r(v99, splat(1u32 as u32));
																	v138 = a0.wrapping_add(320u64);
																	v139 = (((v138 as u64)) as *const u32).read_unaligned();
																	v141 = 384u32.wrapping_add(16u32.wrapping_mul(v139));
																	v142 = a0.wrapping_add(324u64);
																	v143 = (((v142 as u64)) as *const u32).read_unaligned();
																	v144 = 8u32.wrapping_mul(v143);
																	v146 = add_r(splat(v141 as u32), mul_r(splat(v144 as u32), v137));
																	v147 = mul_r(splat(8u32 as u32), a2);
																	v148 = add_r(v146, v147);
																	v151 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v148), 1);
																	v152 = sub_r(v100, splat(1u32 as u32));
																	v153 = (((v138 as u64)) as *const u32).read_unaligned();
																	v155 = 384u32.wrapping_add(16u32.wrapping_mul(v153));
																	v156 = (((v142 as u64)) as *const u32).read_unaligned();
																	v157 = 8u32.wrapping_mul(v156);
																	v160 = add_r(add_r(splat(v155 as u32), mul_r(splat(v157 as u32), v152)), v147);
																	v163 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v127, v160), 1);
																	v165 = ceq_r(a3, splat(3u32 as u32));
																	v166 = bic_r(v127, v165);
																	v168 = and_r(lt64s(v151, v163), splat(1));
																	v174 = bsl_r(v127, ceq_r(cne_r(bsl_r(v166, and_r(lt64s(v163, v151), splat(1)), v168), R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1])), v125);
																	v177 = v174;
																	break 'b28;
																} else {
																	v177 = v125;
																	break 'b28;
																}
															}
															v178 = bsl_r(v119, v177, v108);
															v131 = v178;
															break 'b27;
														} else {
															v131 = v108;
															break 'b27;
														}
													}
													'b31: {
														v132 = v131;
														v133 = and_r(v114, v132);
														v134 = bic_r(v114, v132);
														v135 = any(&v133);
														if v135 {
															v181 = bsl_r(v133, sub_r(v97, splat(1u32 as u32)), v97);
															v182 = bsl_r(v133, v100, v101);
															v183 = i9d950ad87cdac007(cx, fp.wrapping_add(4096), v133, a0, v100, a2);
															v184 = bsl_r(v133, v183, v100);
															(v187, v188, v189) = (v182, v181, v184);
															break 'b31;
														} else {
															(v187, v188, v189) = (v101, v97, v100);
															break 'b31;
														}
													}
													'b34: {
														v190 = any(&v134);
														if v190 {
															v193 = bsl_r(v134, sub_r(v98, splat(1u32 as u32)), v98);
															v194 = bsl_r(v134, v99, v187);
															v195 = i9d950ad87cdac007(cx, fp.wrapping_add(4096), v134, a0, v99, a2);
															v196 = bsl_r(v134, v195, v99);
															(v199, v200, v201) = (v194, v193, v196);
															break 'b34;
														} else {
															(v199, v200, v201) = (v187, v98, v99);
															break 'b34;
														}
													}
													'b37: {
														v203 = ceq_r(v102, splat(0u32 as u32));
														v204 = and_r(v114, v203);
														v205 = bic_r(v114, v203);
														v206 = bsl_r(v204, v199, v103);
														v207 = any(&v205);
														if v207 {
															v209 = sub_r(v102, splat(1u32 as u32));
															v211 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
															v213 = 384u32.wrapping_add(16u32.wrapping_mul(v211));
															v215 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v216 = 8u32.wrapping_mul(v215);
															v218 = add_r(splat(v213 as u32), mul_r(splat(v216 as u32), v209));
															v222 = add_r(v218, mul_r(splat(8u32 as u32), add_r(add_r(a2, splat(1u32 as u32)), splat(0u32 as u32))));
															v224 = add64(splat64(a0 as u64), cat_w(v222, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v222); stj_u64(v205, cat_w(v199, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															break 'b37;
														} else {
															break 'b37;
														}
													}
													v229 = bsl_r(v114, v199, v102);
													(v96, v97, v98, v99, v100, v101, v102, v103) = (v114, v188, v200, v201, v189, v199, v229, v206);
													continue 'l17;
												} else {
													break 'b22;
												}
											} else {
												break 'b22;
											}
										}
										v106 = bsl_r(v69, v99, v100);
										(v33, v34, v35, v36, v37, v38) = (v69, v106, v74, v101, v102, v103);
										continue 'l6;
									}
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v41 = sub_r(v37, splat(1u32 as u32));
					v43 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v45 = 384u32.wrapping_add(16u32.wrapping_mul(v43));
					v47 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v48 = 8u32.wrapping_mul(v47);
					v50 = add_r(splat(v45 as u32), mul_r(splat(v48 as u32), v41));
					v54 = add_r(v50, mul_r(splat(8u32 as u32), add_r(add_r(a2, splat(1u32 as u32)), splat(0u32 as u32))));
					{ let i = words1(v54); stj_u64(v27, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v58 = bsl_r(v27, v38, v19);
					v60 = cle_r(v35, splat(1u32 as u32));
					v61 = and_r(v27, v60);
					v62 = orr_r(v20, v61);
					v63 = bic_r(v27, v62);
					v65 = bsl_r(v63, mul_r(v21, splat(2u32 as u32)), v21);
					(v18, v19, v20, v21, v22) = (v63, v58, v62, v65, v36);
					continue 'l1;
				}
			} else {
				return v19;
			}
		} else {
			return v19;
		}
	}
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie936edf875b438b9(cx: Cx) {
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
	ia3ae95952b1f2439(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wn_slot_bytes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie93de46a7e319907(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		if ((a1 == 0u32)) {
			v11 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
			v14 = 8u32.wrapping_add(8u32.wrapping_mul(v11)).wrapping_add(48u32);
			v23 = v14;
			break 'b3;
		} else {
			v17 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
			v21 = 8u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))).wrapping_add(8u32);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie93ec48090d2816f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(44544);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v107 != 0u64)) {
					v112 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v113 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v112);
					ia55a5d7a8b2c156f(cx, fp.wrapping_add(27648), v103, v113, add_r(splat(336u32 as u32), mul_r(splat(4488u32 as u32), v94)));
					return ;
				} else {
					if v104 {
						v119 = (fp as u64).wrapping_add(19968);
						v120 = (fp as u64).wrapping_add(43008);
						ibf9ae94d8f0d1c22(cx, fp.wrapping_add(27648), v103, v53, v71, v119.wrapping_sub(v120));
						v123 = fla((fp as u64).wrapping_add(19968), 216);
						v124 = (l64(v123)[first(&v103) & 7] as u64);
						core::ptr::copy((v124 as u64) as *const u8, (v119 as u64) as *mut u8, 216);
						v127 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v127);
						v130 = (((v68.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v131 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v130);
						v133 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v134 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v133);
						icc190d86d4f08b7d(cx, fp.wrapping_add(27648), v103, v119, v128, v131, v134, v94);
						return ;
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

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94dec17f6b7d845(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `st_windowed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie96f70585dc76d8a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v11 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v12 = ceq_r(v11, splat(6u32 as u32));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add_r(a1, splat(12u32 as u32));
				v19 = add64(splat64(a0 as u64), cat_w(v17, R([vdupq_n_u32(0); 1])));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v17), 1);
				v23 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v20, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v24 = v23;
				v25 = bic_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v17), 1);
					v35 = bsl_r(v25, ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v31, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]), splat(4u32 as u32)), v23);
					v38 = v35;
					break 'b6;
				} else {
					v38 = v23;
					break 'b6;
				}
			}
			v39 = bsl_r(v14, v38, v12);
			v29 = v39;
			break 'b5;
		} else {
			v29 = v12;
			break 'b5;
		}
	}
	return v29;
}

/// `wn_slot_bytes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9711e70d2262d6e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 0u32)) {
				v21 = lda_u32(add64(a0, splat64(384u64 as u64)), v1);
				v24 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), v21)), splat(48u32 as u32));
				v18 = v24;
				break 'b5;
			} else {
				v27 = lda_u32(add64(a0, splat64(384u64 as u64)), v1);
				v31 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), add_r(v27, splat(1u32 as u32)))), splat(8u32 as u32));
				v18 = v31;
				break 'b5;
			}
		} else {
			v16 = ie93de46a7e319907(cx, fp.wrapping_add(0), v1, v8, a1);
			v18 = splat(v16 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9b5ef714534496c(cx: Cx) {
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
	i5436745907548e43(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

