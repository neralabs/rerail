//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7c13caf53234c0b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		i2508edd146be87ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i638a9541bfbd86ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v54 = v46.wrapping_mul(v44);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7c1e12b2284e9267(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i84e307049da619ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7cb80fad8ae2cd40(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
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

/// `enc_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d030f95fc155eeb(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v26: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v64: u32;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v41 = clt_r(a1, splat(8u32 as u32));
						v42 = bic_r(v21, v41);
						v45 = clt_r(splat(v22 as u32), bsl_r(v42, splat(8u32 as u32), a1));
						v46 = and_r(v21, v45);
						v47 = any(&v46);
						if v47 {
							v50 = v23;
							v51 = bic_r(v46, v50);
							v55 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v22) as u64)) as u64)), v51);
							v59 = bsl_r(v46, orr_r(v23, ceq_r(v55, a2)), v23);
							v60 = bic_r(v46, v13);
							v61 = any(&v60);
							if v61 {
								v64 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v60, v64, v59);
								continue 'l3;
							} else {
								v26 = v59;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
				v29 = bic_r(v14, v28);
				v31 = lda_u8(add64(a0, splat64(48u64 as u64)), v29);
				v34 = ceq_r(v31, splat(0u32 as u32));
				v35 = bic_r(v29, v34);
				v38 = bsl_r(v14, bsl_r(v29, bsl_r(v35, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v38;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `k0_relation`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d08255d13ec9ca5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v13 = i4e7008642499de96(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			sta_u32(a3, v16, a1);
			(v22, v23) = (v16, 3u32);
			break 'b3;
		} else {
			(v22, v23) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v24 = bic_r(v0, v22);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u64(add64(a0, splat64(16u64 as u64)), v24);
			v33 = lda_u32(add64(v28, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v13)), R([vdupq_n_u32(0); 2]))), v24);
			sta_u64(a2, v24, cat_w(v33, R([vdupq_n_u32(0); 2])));
			v36 = bsl_r(v24, splat(4294967295u32 as u32), splat(v23 as u32));
			v39 = v36;
			break 'b6;
		} else {
			v39 = splat(v23 as u32);
			break 'b6;
		}
	}
	return v39;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d3b21ef511ce2a8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v41: R<2>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v104: u64;
	let mut v105: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v155: R<2>;
	let mut v151: u32;
	let mut v153: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u64;
	let mut v303: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v353: u32;
	let mut v354: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v397: u32;
	let mut v398: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v442: u64;
	let mut v446: u32;
	let mut v451: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v580: u32;
	let mut v581: u64;
	let mut v582: u32;
	let mut v583: u64;
	let mut v585: u64;
	let mut v589: u32;
	let mut v594: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u32;
	let mut v726: u64;
	let mut v728: u64;
	let mut v732: u32;
	let mut v737: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v866: u32;
	let mut v867: u64;
	let mut v868: u32;
	let mut v869: u64;
	let mut v871: u64;
	let mut v875: u32;
	let mut v880: u64;
	let mut v881: u32;
	let mut v882: u64;
	let mut v885: u32;
	let mut v886: u64;
	let mut v889: u32;
	let mut v890: u64;
	let mut v893: u32;
	let mut v894: u64;
	let mut v897: u32;
	let mut v898: u64;
	let mut v901: u32;
	let mut v902: u64;
	let mut v905: u32;
	let mut v906: u64;
	let mut v909: u32;
	let mut v910: u64;
	let mut v913: u32;
	let mut v914: u64;
	let mut v917: u32;
	let mut v918: u64;
	let mut v921: u32;
	let mut v922: u64;
	let mut v925: u32;
	let mut v926: u64;
	let mut v929: u32;
	let mut v930: u64;
	let mut v933: u32;
	let mut v934: u64;
	let mut v937: u32;
	let mut v938: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v945: u32;
	let mut v946: u64;
	let mut v949: u32;
	let mut v950: u64;
	let mut v953: u32;
	let mut v954: u64;
	let mut v957: u32;
	let mut v958: u64;
	let mut v961: u32;
	let mut v962: u64;
	let mut v965: u32;
	let mut v966: u64;
	let mut v969: u32;
	let mut v970: u64;
	let mut v973: u32;
	let mut v974: u64;
	let mut v977: u32;
	let mut v978: u64;
	let mut v981: u32;
	let mut v982: u64;
	let mut v985: u32;
	let mut v986: u64;
	let mut v989: u32;
	let mut v990: u64;
	let mut v993: u32;
	let mut v994: u64;
	let mut v997: u32;
	let mut v998: u64;
	let mut v1001: u32;
	let mut v1002: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1009: u32;
	let mut v1010: u64;
	let mut v1011: u32;
	let mut v1012: u64;
	let mut v1014: u64;
	let mut v1018: u32;
	let mut v1023: u64;
	let mut v1024: u32;
	let mut v1025: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1152: u32;
	let mut v1153: u64;
	let mut v1154: u32;
	let mut v1155: u64;
	let mut v1157: u64;
	let mut v1161: u32;
	let mut v1166: u64;
	let mut v1167: u32;
	let mut v1168: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1295: u32;
	let mut v1296: u64;
	let mut v1297: u32;
	let mut v1298: u64;
	let mut v1300: u64;
	let mut v1304: u32;
	let mut v1309: u64;
	let mut v1310: u32;
	let mut v1311: u64;
	let mut v1314: u32;
	let mut v1315: u64;
	let mut v1318: u32;
	let mut v1319: u64;
	let mut v1322: u32;
	let mut v1323: u64;
	let mut v1326: u32;
	let mut v1327: u64;
	let mut v1330: u32;
	let mut v1331: u64;
	let mut v1334: u32;
	let mut v1335: u64;
	let mut v1338: u32;
	let mut v1339: u64;
	let mut v1342: u32;
	let mut v1343: u64;
	let mut v1346: u32;
	let mut v1347: u64;
	let mut v1350: u32;
	let mut v1351: u64;
	let mut v1354: u32;
	let mut v1355: u64;
	let mut v1358: u32;
	let mut v1359: u64;
	let mut v1362: u32;
	let mut v1363: u64;
	let mut v1366: u32;
	let mut v1367: u64;
	let mut v1370: u32;
	let mut v1371: u64;
	let mut v1374: u32;
	let mut v1375: u64;
	let mut v1378: u32;
	let mut v1379: u64;
	let mut v1382: u32;
	let mut v1383: u64;
	let mut v1386: u32;
	let mut v1387: u64;
	let mut v1390: u32;
	let mut v1391: u64;
	let mut v1394: u32;
	let mut v1395: u64;
	let mut v1398: u32;
	let mut v1399: u64;
	let mut v1402: u32;
	let mut v1403: u64;
	let mut v1406: u32;
	let mut v1407: u64;
	let mut v1410: u32;
	let mut v1411: u64;
	let mut v1414: u32;
	let mut v1415: u64;
	let mut v1418: u32;
	let mut v1419: u64;
	let mut v1422: u32;
	let mut v1423: u64;
	let mut v1426: u32;
	let mut v1427: u64;
	let mut v1430: u32;
	let mut v1431: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1438: u32;
	let mut v1439: u64;
	let mut v1440: u32;
	let mut v1441: u64;
	let mut v1443: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (cx.fp as u64).wrapping_add(7936);
	v98 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v100 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v100 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v104 = (((v98.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v105 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v105 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v109 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v105);
			v113 = a1.wrapping_add((((v105.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v116 = a2.wrapping_add(((v105.wrapping_mul(v95) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = a4.wrapping_add(v122);
			v124 = a5.wrapping_add(v122);
			v127 = add_r(splat(a27.wrapping_sub(v109).wrapping_mul(8u32) as u32), a28);
			v132 = (((v123.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v133 = cge_r(v127, splat(v132 as u32));
			v134 = v133;
			v135 = bic_r(v41, v134);
			v136 = any(&v135);
			if v136 {
				'b8: {
					v139 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v140 = (v139 != 0u32);
					if v140 {
						v155 = splat(if v140 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v151 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v153 = bsl_r(v135, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v155 = v153;
						break 'b8;
					}
				}
				v156 = bsl_r(v135, v155, v133);
				v143 = v156;
				break 'b7;
			} else {
				v143 = v133;
				break 'b7;
			}
		}
		v144 = v143;
		v145 = and_r(v41, v144);
		v146 = bic_r(v41, v145);
		v147 = any(&v146);
		if v147 {
			'b13: {
				v158 = v116.wrapping_add(16u64);
				v159 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v159.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v165 = v113.wrapping_add(16u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v166);
					(((v167.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v170 = (((v165 as u64)) as *const u32).read_unaligned();
					v171 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v170);
					(((v171.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v165 as u64)) as *const u32).read_unaligned();
					v175 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v174);
					(((v175.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v165 as u64)) as *const u32).read_unaligned();
					v179 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v178);
					(((v179.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v165 as u64)) as *const u32).read_unaligned();
					v183 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v182);
					(((v183.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v165 as u64)) as *const u32).read_unaligned();
					v187 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v186);
					(((v187.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v165 as u64)) as *const u32).read_unaligned();
					v191 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v190);
					(((v191.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v165 as u64)) as *const u32).read_unaligned();
					v195 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v194);
					(((v195.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v165 as u64)) as *const u32).read_unaligned();
					v199 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v198);
					(((v199.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v165 as u64)) as *const u32).read_unaligned();
					v203 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v202);
					(((v203.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v165 as u64)) as *const u32).read_unaligned();
					v207 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v206);
					(((v207.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v165 as u64)) as *const u32).read_unaligned();
					v211 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v210);
					(((v211.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v165 as u64)) as *const u32).read_unaligned();
					v215 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v214);
					(((v215.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v218 = (((v165 as u64)) as *const u32).read_unaligned();
					v219 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v218);
					(((v219.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v165 as u64)) as *const u32).read_unaligned();
					v223 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v222);
					(((v223.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v165 as u64)) as *const u32).read_unaligned();
					v227 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v226);
					(((v227.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v165 as u64)) as *const u32).read_unaligned();
					v231 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v230);
					(((v231.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v165 as u64)) as *const u32).read_unaligned();
					v235 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v234);
					(((v235.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v165 as u64)) as *const u32).read_unaligned();
					v239 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v238);
					(((v239.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v165 as u64)) as *const u32).read_unaligned();
					v243 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v242);
					(((v243.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v165 as u64)) as *const u32).read_unaligned();
					v247 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v246);
					(((v247.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v165 as u64)) as *const u32).read_unaligned();
					v251 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v250);
					(((v251.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v165 as u64)) as *const u32).read_unaligned();
					v255 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v254);
					(((v255.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v165 as u64)) as *const u32).read_unaligned();
					v259 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v258);
					(((v259.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v165 as u64)) as *const u32).read_unaligned();
					v263 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v262);
					(((v263.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v165 as u64)) as *const u32).read_unaligned();
					v267 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v266);
					(((v267.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v165 as u64)) as *const u32).read_unaligned();
					v271 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v270);
					(((v271.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v165 as u64)) as *const u32).read_unaligned();
					v275 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v274);
					(((v275.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v165 as u64)) as *const u32).read_unaligned();
					v279 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v278);
					(((v279.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v165 as u64)) as *const u32).read_unaligned();
					v283 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v282);
					(((v283.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v165 as u64)) as *const u32).read_unaligned();
					v287 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v286);
					(((v287.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v165 as u64)) as *const u32).read_unaligned();
					v291 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v290);
					(((v291.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v294 = (((v165 as u64)) as *const u32).read_unaligned();
					v295 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v294);
					v296 = (((v165 as u64)) as *const u32).read_unaligned();
					v297 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v296);
					v299 = (((v297.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v295, v299);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v303 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v303.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v308 = v113.wrapping_add(20u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					v310 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v309);
					(((v310.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v313 = (((v308 as u64)) as *const u32).read_unaligned();
					v314 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v313);
					(((v314.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v317 = (((v308 as u64)) as *const u32).read_unaligned();
					v318 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v317);
					(((v318.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v321 = (((v308 as u64)) as *const u32).read_unaligned();
					v322 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v321);
					(((v322.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v325 = (((v308 as u64)) as *const u32).read_unaligned();
					v326 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v325);
					(((v326.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v329 = (((v308 as u64)) as *const u32).read_unaligned();
					v330 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v329);
					(((v330.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v333 = (((v308 as u64)) as *const u32).read_unaligned();
					v334 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v333);
					(((v334.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v337 = (((v308 as u64)) as *const u32).read_unaligned();
					v338 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v337);
					(((v338.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v341 = (((v308 as u64)) as *const u32).read_unaligned();
					v342 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v341);
					(((v342.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v345 = (((v308 as u64)) as *const u32).read_unaligned();
					v346 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v345);
					(((v346.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v349 = (((v308 as u64)) as *const u32).read_unaligned();
					v350 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v349);
					(((v350.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v353 = (((v308 as u64)) as *const u32).read_unaligned();
					v354 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v353);
					(((v354.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v357 = (((v308 as u64)) as *const u32).read_unaligned();
					v358 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v357);
					(((v358.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v361 = (((v308 as u64)) as *const u32).read_unaligned();
					v362 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v361);
					(((v362.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v365 = (((v308 as u64)) as *const u32).read_unaligned();
					v366 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v365);
					(((v366.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v369 = (((v308 as u64)) as *const u32).read_unaligned();
					v370 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v369);
					(((v370.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v373 = (((v308 as u64)) as *const u32).read_unaligned();
					v374 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v373);
					(((v374.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v377 = (((v308 as u64)) as *const u32).read_unaligned();
					v378 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v377);
					(((v378.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v381 = (((v308 as u64)) as *const u32).read_unaligned();
					v382 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v381);
					(((v382.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v385 = (((v308 as u64)) as *const u32).read_unaligned();
					v386 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v385);
					(((v386.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v389 = (((v308 as u64)) as *const u32).read_unaligned();
					v390 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v389);
					(((v390.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v393 = (((v308 as u64)) as *const u32).read_unaligned();
					v394 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v393);
					(((v394.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v397 = (((v308 as u64)) as *const u32).read_unaligned();
					v398 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v397);
					(((v398.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v401 = (((v308 as u64)) as *const u32).read_unaligned();
					v402 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v401);
					(((v402.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v405 = (((v308 as u64)) as *const u32).read_unaligned();
					v406 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v405);
					(((v406.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v409 = (((v308 as u64)) as *const u32).read_unaligned();
					v410 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v409);
					(((v410.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v413 = (((v308 as u64)) as *const u32).read_unaligned();
					v414 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v413);
					(((v414.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v417 = (((v308 as u64)) as *const u32).read_unaligned();
					v418 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v417);
					(((v418.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v421 = (((v308 as u64)) as *const u32).read_unaligned();
					v422 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v421);
					(((v422.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v425 = (((v308 as u64)) as *const u32).read_unaligned();
					v426 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v425);
					(((v426.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v429 = (((v308 as u64)) as *const u32).read_unaligned();
					v430 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v429);
					(((v430.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v433 = (((v308 as u64)) as *const u32).read_unaligned();
					v434 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v433);
					(((v434.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v437 = (((v308 as u64)) as *const u32).read_unaligned();
					v438 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v437);
					v439 = (((v308 as u64)) as *const u32).read_unaligned();
					v440 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v439);
					v442 = (((v440.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v438, v442);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v446 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v446.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v451 = v113.wrapping_add(24u64);
					v452 = (((v451 as u64)) as *const u32).read_unaligned();
					v453 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v452);
					(((v453.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v456 = (((v451 as u64)) as *const u32).read_unaligned();
					v457 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v456);
					(((v457.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v460 = (((v451 as u64)) as *const u32).read_unaligned();
					v461 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v460);
					(((v461.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v464 = (((v451 as u64)) as *const u32).read_unaligned();
					v465 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v464);
					(((v465.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v468 = (((v451 as u64)) as *const u32).read_unaligned();
					v469 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v468);
					(((v469.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v472 = (((v451 as u64)) as *const u32).read_unaligned();
					v473 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v472);
					(((v473.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v476 = (((v451 as u64)) as *const u32).read_unaligned();
					v477 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v476);
					(((v477.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v480 = (((v451 as u64)) as *const u32).read_unaligned();
					v481 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v480);
					(((v481.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v484 = (((v451 as u64)) as *const u32).read_unaligned();
					v485 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v484);
					(((v485.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v488 = (((v451 as u64)) as *const u32).read_unaligned();
					v489 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v488);
					(((v489.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v492 = (((v451 as u64)) as *const u32).read_unaligned();
					v493 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v492);
					(((v493.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v496 = (((v451 as u64)) as *const u32).read_unaligned();
					v497 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v496);
					(((v497.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v500 = (((v451 as u64)) as *const u32).read_unaligned();
					v501 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v500);
					(((v501.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v504 = (((v451 as u64)) as *const u32).read_unaligned();
					v505 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v504);
					(((v505.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v508 = (((v451 as u64)) as *const u32).read_unaligned();
					v509 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v508);
					(((v509.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v512 = (((v451 as u64)) as *const u32).read_unaligned();
					v513 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v512);
					(((v513.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v516 = (((v451 as u64)) as *const u32).read_unaligned();
					v517 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v516);
					(((v517.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v520 = (((v451 as u64)) as *const u32).read_unaligned();
					v521 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v520);
					(((v521.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v524 = (((v451 as u64)) as *const u32).read_unaligned();
					v525 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v524);
					(((v525.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v528 = (((v451 as u64)) as *const u32).read_unaligned();
					v529 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v528);
					(((v529.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v532 = (((v451 as u64)) as *const u32).read_unaligned();
					v533 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v532);
					(((v533.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v536 = (((v451 as u64)) as *const u32).read_unaligned();
					v537 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v536);
					(((v537.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v540 = (((v451 as u64)) as *const u32).read_unaligned();
					v541 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v540);
					(((v541.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v544 = (((v451 as u64)) as *const u32).read_unaligned();
					v545 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v544);
					(((v545.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v548 = (((v451 as u64)) as *const u32).read_unaligned();
					v549 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v548);
					(((v549.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v552 = (((v451 as u64)) as *const u32).read_unaligned();
					v553 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v552);
					(((v553.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v556 = (((v451 as u64)) as *const u32).read_unaligned();
					v557 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v556);
					(((v557.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v560 = (((v451 as u64)) as *const u32).read_unaligned();
					v561 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v560);
					(((v561.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v564 = (((v451 as u64)) as *const u32).read_unaligned();
					v565 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v564);
					(((v565.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v568 = (((v451 as u64)) as *const u32).read_unaligned();
					v569 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v568);
					(((v569.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v572 = (((v451 as u64)) as *const u32).read_unaligned();
					v573 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v572);
					(((v573.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v576 = (((v451 as u64)) as *const u32).read_unaligned();
					v577 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v576);
					(((v577.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v580 = (((v451 as u64)) as *const u32).read_unaligned();
					v581 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v580);
					v582 = (((v451 as u64)) as *const u32).read_unaligned();
					v583 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v582);
					v585 = (((v583.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v581, v585);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v589 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v589.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v594 = v113.wrapping_add(28u64);
					v595 = (((v594 as u64)) as *const u32).read_unaligned();
					v596 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v595);
					(((v596.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v599 = (((v594 as u64)) as *const u32).read_unaligned();
					v600 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v599);
					(((v600.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v603 = (((v594 as u64)) as *const u32).read_unaligned();
					v604 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v603);
					(((v604.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v607 = (((v594 as u64)) as *const u32).read_unaligned();
					v608 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v607);
					(((v608.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v611 = (((v594 as u64)) as *const u32).read_unaligned();
					v612 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v611);
					(((v612.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v615 = (((v594 as u64)) as *const u32).read_unaligned();
					v616 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v615);
					(((v616.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v619 = (((v594 as u64)) as *const u32).read_unaligned();
					v620 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v619);
					(((v620.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v623 = (((v594 as u64)) as *const u32).read_unaligned();
					v624 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v623);
					(((v624.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v627 = (((v594 as u64)) as *const u32).read_unaligned();
					v628 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v627);
					(((v628.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v631 = (((v594 as u64)) as *const u32).read_unaligned();
					v632 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v631);
					(((v632.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v635 = (((v594 as u64)) as *const u32).read_unaligned();
					v636 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v635);
					(((v636.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v639 = (((v594 as u64)) as *const u32).read_unaligned();
					v640 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v639);
					(((v640.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v643 = (((v594 as u64)) as *const u32).read_unaligned();
					v644 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v643);
					(((v644.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v647 = (((v594 as u64)) as *const u32).read_unaligned();
					v648 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v647);
					(((v648.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v651 = (((v594 as u64)) as *const u32).read_unaligned();
					v652 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v651);
					(((v652.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v655 = (((v594 as u64)) as *const u32).read_unaligned();
					v656 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v655);
					(((v656.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v659 = (((v594 as u64)) as *const u32).read_unaligned();
					v660 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v659);
					(((v660.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v663 = (((v594 as u64)) as *const u32).read_unaligned();
					v664 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v663);
					(((v664.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v667 = (((v594 as u64)) as *const u32).read_unaligned();
					v668 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v667);
					(((v668.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v671 = (((v594 as u64)) as *const u32).read_unaligned();
					v672 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v671);
					(((v672.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v675 = (((v594 as u64)) as *const u32).read_unaligned();
					v676 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v675);
					(((v676.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v679 = (((v594 as u64)) as *const u32).read_unaligned();
					v680 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v679);
					(((v680.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v683 = (((v594 as u64)) as *const u32).read_unaligned();
					v684 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v683);
					(((v684.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v687 = (((v594 as u64)) as *const u32).read_unaligned();
					v688 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v687);
					(((v688.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v691 = (((v594 as u64)) as *const u32).read_unaligned();
					v692 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v691);
					(((v692.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v695 = (((v594 as u64)) as *const u32).read_unaligned();
					v696 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v695);
					(((v696.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v699 = (((v594 as u64)) as *const u32).read_unaligned();
					v700 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v699);
					(((v700.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v703 = (((v594 as u64)) as *const u32).read_unaligned();
					v704 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v703);
					(((v704.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v707 = (((v594 as u64)) as *const u32).read_unaligned();
					v708 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v707);
					(((v708.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v711 = (((v594 as u64)) as *const u32).read_unaligned();
					v712 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v711);
					(((v712.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v715 = (((v594 as u64)) as *const u32).read_unaligned();
					v716 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v715);
					(((v716.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v719 = (((v594 as u64)) as *const u32).read_unaligned();
					v720 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v719);
					(((v720.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v723 = (((v594 as u64)) as *const u32).read_unaligned();
					v724 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v723);
					v725 = (((v594 as u64)) as *const u32).read_unaligned();
					v726 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v725);
					v728 = (((v726.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v724, v728);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v732 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v732.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v737 = v113.wrapping_add(32u64);
					v738 = (((v737 as u64)) as *const u32).read_unaligned();
					v739 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v738);
					(((v739.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v742 = (((v737 as u64)) as *const u32).read_unaligned();
					v743 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v742);
					(((v743.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v746 = (((v737 as u64)) as *const u32).read_unaligned();
					v747 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v746);
					(((v747.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v750 = (((v737 as u64)) as *const u32).read_unaligned();
					v751 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v750);
					(((v751.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v754 = (((v737 as u64)) as *const u32).read_unaligned();
					v755 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v754);
					(((v755.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v758 = (((v737 as u64)) as *const u32).read_unaligned();
					v759 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v758);
					(((v759.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v762 = (((v737 as u64)) as *const u32).read_unaligned();
					v763 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v762);
					(((v763.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v766 = (((v737 as u64)) as *const u32).read_unaligned();
					v767 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v766);
					(((v767.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v770 = (((v737 as u64)) as *const u32).read_unaligned();
					v771 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v770);
					(((v771.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v774 = (((v737 as u64)) as *const u32).read_unaligned();
					v775 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v774);
					(((v775.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v778 = (((v737 as u64)) as *const u32).read_unaligned();
					v779 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v778);
					(((v779.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v782 = (((v737 as u64)) as *const u32).read_unaligned();
					v783 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v782);
					(((v783.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v786 = (((v737 as u64)) as *const u32).read_unaligned();
					v787 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v786);
					(((v787.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v790 = (((v737 as u64)) as *const u32).read_unaligned();
					v791 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v790);
					(((v791.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v794 = (((v737 as u64)) as *const u32).read_unaligned();
					v795 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v794);
					(((v795.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v798 = (((v737 as u64)) as *const u32).read_unaligned();
					v799 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v798);
					(((v799.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v802 = (((v737 as u64)) as *const u32).read_unaligned();
					v803 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v802);
					(((v803.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v806 = (((v737 as u64)) as *const u32).read_unaligned();
					v807 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v806);
					(((v807.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v810 = (((v737 as u64)) as *const u32).read_unaligned();
					v811 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v810);
					(((v811.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v814 = (((v737 as u64)) as *const u32).read_unaligned();
					v815 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v814);
					(((v815.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v818 = (((v737 as u64)) as *const u32).read_unaligned();
					v819 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v818);
					(((v819.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v822 = (((v737 as u64)) as *const u32).read_unaligned();
					v823 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v822);
					(((v823.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v826 = (((v737 as u64)) as *const u32).read_unaligned();
					v827 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v826);
					(((v827.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v830 = (((v737 as u64)) as *const u32).read_unaligned();
					v831 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v830);
					(((v831.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v834 = (((v737 as u64)) as *const u32).read_unaligned();
					v835 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v834);
					(((v835.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v838 = (((v737 as u64)) as *const u32).read_unaligned();
					v839 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v838);
					(((v839.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v842 = (((v737 as u64)) as *const u32).read_unaligned();
					v843 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v842);
					(((v843.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v846 = (((v737 as u64)) as *const u32).read_unaligned();
					v847 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v846);
					(((v847.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v850 = (((v737 as u64)) as *const u32).read_unaligned();
					v851 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v850);
					(((v851.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v854 = (((v737 as u64)) as *const u32).read_unaligned();
					v855 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v854);
					(((v855.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v858 = (((v737 as u64)) as *const u32).read_unaligned();
					v859 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v858);
					(((v859.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v862 = (((v737 as u64)) as *const u32).read_unaligned();
					v863 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v862);
					(((v863.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v866 = (((v737 as u64)) as *const u32).read_unaligned();
					v867 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v866);
					v868 = (((v737 as u64)) as *const u32).read_unaligned();
					v869 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v868);
					v871 = (((v869.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v867, v871);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v875 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v875.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v880 = v113.wrapping_add(36u64);
					v881 = (((v880 as u64)) as *const u32).read_unaligned();
					v882 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v881);
					(((v882.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v885 = (((v880 as u64)) as *const u32).read_unaligned();
					v886 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v885);
					(((v886.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v889 = (((v880 as u64)) as *const u32).read_unaligned();
					v890 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v889);
					(((v890.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v893 = (((v880 as u64)) as *const u32).read_unaligned();
					v894 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v893);
					(((v894.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v897 = (((v880 as u64)) as *const u32).read_unaligned();
					v898 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v897);
					(((v898.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v901 = (((v880 as u64)) as *const u32).read_unaligned();
					v902 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v901);
					(((v902.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v905 = (((v880 as u64)) as *const u32).read_unaligned();
					v906 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v905);
					(((v906.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v909 = (((v880 as u64)) as *const u32).read_unaligned();
					v910 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v909);
					(((v910.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v913 = (((v880 as u64)) as *const u32).read_unaligned();
					v914 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v913);
					(((v914.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v917 = (((v880 as u64)) as *const u32).read_unaligned();
					v918 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v917);
					(((v918.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v921 = (((v880 as u64)) as *const u32).read_unaligned();
					v922 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v921);
					(((v922.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v925 = (((v880 as u64)) as *const u32).read_unaligned();
					v926 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v925);
					(((v926.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v929 = (((v880 as u64)) as *const u32).read_unaligned();
					v930 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v929);
					(((v930.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v933 = (((v880 as u64)) as *const u32).read_unaligned();
					v934 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v933);
					(((v934.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v937 = (((v880 as u64)) as *const u32).read_unaligned();
					v938 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v937);
					(((v938.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v941 = (((v880 as u64)) as *const u32).read_unaligned();
					v942 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v941);
					(((v942.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v945 = (((v880 as u64)) as *const u32).read_unaligned();
					v946 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v945);
					(((v946.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v949 = (((v880 as u64)) as *const u32).read_unaligned();
					v950 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v949);
					(((v950.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v953 = (((v880 as u64)) as *const u32).read_unaligned();
					v954 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v953);
					(((v954.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v957 = (((v880 as u64)) as *const u32).read_unaligned();
					v958 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v957);
					(((v958.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v961 = (((v880 as u64)) as *const u32).read_unaligned();
					v962 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v961);
					(((v962.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v965 = (((v880 as u64)) as *const u32).read_unaligned();
					v966 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v965);
					(((v966.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v969 = (((v880 as u64)) as *const u32).read_unaligned();
					v970 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v969);
					(((v970.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v973 = (((v880 as u64)) as *const u32).read_unaligned();
					v974 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v973);
					(((v974.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v977 = (((v880 as u64)) as *const u32).read_unaligned();
					v978 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v977);
					(((v978.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v981 = (((v880 as u64)) as *const u32).read_unaligned();
					v982 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v981);
					(((v982.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v985 = (((v880 as u64)) as *const u32).read_unaligned();
					v986 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v985);
					(((v986.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v989 = (((v880 as u64)) as *const u32).read_unaligned();
					v990 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v989);
					(((v990.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v993 = (((v880 as u64)) as *const u32).read_unaligned();
					v994 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v993);
					(((v994.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v997 = (((v880 as u64)) as *const u32).read_unaligned();
					v998 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v997);
					(((v998.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1001 = (((v880 as u64)) as *const u32).read_unaligned();
					v1002 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1001);
					(((v1002.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1005 = (((v880 as u64)) as *const u32).read_unaligned();
					v1006 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1005);
					(((v1006.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1009 = (((v880 as u64)) as *const u32).read_unaligned();
					v1010 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1009);
					v1011 = (((v880 as u64)) as *const u32).read_unaligned();
					v1012 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1011);
					v1014 = (((v1012.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1010, v1014);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1018 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v1018.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1023 = v113.wrapping_add(40u64);
					v1024 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1025 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1024);
					(((v1025.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1028 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1029 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1028);
					(((v1029.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1032 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1033 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1032);
					(((v1033.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1036 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1037 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1036);
					(((v1037.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1040 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1041 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1040);
					(((v1041.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1044 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1045 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1044);
					(((v1045.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1048 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1049 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1048);
					(((v1049.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1052 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1053 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1052);
					(((v1053.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1056 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1057 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1056);
					(((v1057.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1060 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1061 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1060);
					(((v1061.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1064 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1065 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1064);
					(((v1065.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1068 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1069 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1068);
					(((v1069.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1072 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1073 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1072);
					(((v1073.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1076 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1077 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1076);
					(((v1077.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1080 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1081 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1080);
					(((v1081.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1084 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1085 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1084);
					(((v1085.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1088 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1089 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1088);
					(((v1089.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1092 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1093 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1092);
					(((v1093.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1096 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1097 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1096);
					(((v1097.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1100 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1101 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1100);
					(((v1101.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1104 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1105 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1104);
					(((v1105.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1108 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1109 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1108);
					(((v1109.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1112 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1113 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1112);
					(((v1113.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1116 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1117 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1116);
					(((v1117.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1120 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1121 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1120);
					(((v1121.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1124 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1125 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1124);
					(((v1125.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1128 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1129 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1128);
					(((v1129.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1132 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1133 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1132);
					(((v1133.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1136 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1137 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1136);
					(((v1137.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1140 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1141 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1140);
					(((v1141.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1144 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1145 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1144);
					(((v1145.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1148 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1149 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1148);
					(((v1149.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1152 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1153 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1152);
					v1154 = (((v1023 as u64)) as *const u32).read_unaligned();
					v1155 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1154);
					v1157 = (((v1155.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1153, v1157);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1161 = (((v158 as u64)) as *const u32).read_unaligned();
				if ((((v1161.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1166 = v113.wrapping_add(44u64);
					v1167 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1168 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1167);
					(((v1168.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1171 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1172 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1171);
					(((v1172.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1176 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1175);
					(((v1176.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1180 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1179);
					(((v1180.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1184 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1183);
					(((v1184.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1188 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1187);
					(((v1188.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1192 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1191);
					(((v1192.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1196 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1195);
					(((v1196.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1200 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1199);
					(((v1200.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1204 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1203);
					(((v1204.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1208 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1207);
					(((v1208.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1211 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1212 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1211);
					(((v1212.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1216 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1215);
					(((v1216.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1219 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1220 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1219);
					(((v1220.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1224 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1223);
					(((v1224.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1228 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1227);
					(((v1228.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1232 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1231);
					(((v1232.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1236 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1235);
					(((v1236.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1240 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1239);
					(((v1240.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1244 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1243);
					(((v1244.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1248 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1247);
					(((v1248.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1252 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1251);
					(((v1252.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1256 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1255);
					(((v1256.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1260 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1259);
					(((v1260.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1264 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1263);
					(((v1264.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1268 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1267);
					(((v1268.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1272 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1271);
					(((v1272.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1276 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1275);
					(((v1276.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1280 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1279);
					(((v1280.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1284 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1283);
					(((v1284.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1288 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1287);
					(((v1288.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1291 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1292 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1291);
					(((v1292.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1295 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1296 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1295);
					v1297 = (((v1166 as u64)) as *const u32).read_unaligned();
					v1298 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1297);
					v1300 = (((v1298.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1296, v1300);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1304 = (((v158 as u64)) as *const u32).read_unaligned();
			if ((((v1304.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1309 = v113.wrapping_add(48u64);
				v1310 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1311 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1310);
				(((v1311.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1314 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1315 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1314);
				(((v1315.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1318 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1319 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1318);
				(((v1319.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1322 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1323 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1322);
				(((v1323.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1326 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1327 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1326);
				(((v1327.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1330 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1331 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1330);
				(((v1331.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1334 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1335 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1334);
				(((v1335.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1338 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1339 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1338);
				(((v1339.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1342 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1343 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1342);
				(((v1343.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1346 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1347 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1346);
				(((v1347.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1350 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1351 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1350);
				(((v1351.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1354 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1355 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1354);
				(((v1355.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1358 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1359 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1358);
				(((v1359.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1362 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1363 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1362);
				(((v1363.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1366 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1367 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1366);
				(((v1367.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1370 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1371 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1370);
				(((v1371.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1374 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1375 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1374);
				(((v1375.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1378 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1379 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1378);
				(((v1379.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1382 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1383 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1382);
				(((v1383.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1386 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1387 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1386);
				(((v1387.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1390 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1391 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1390);
				(((v1391.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1394 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1395 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1394);
				(((v1395.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1398 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1399 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1398);
				(((v1399.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1402 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1403 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1402);
				(((v1403.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1406 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1407 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1406);
				(((v1407.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1410 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1411 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1410);
				(((v1411.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1414 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1415 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1414);
				(((v1415.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1418 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1419 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1418);
				(((v1419.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1422 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1423 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1422);
				(((v1423.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1426 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1427 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1426);
				(((v1427.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1430 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1431 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1430);
				(((v1431.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1434 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1435 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1434);
				(((v1435.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1438 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1439 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v97, v1438);
				v1440 = (((v1309 as u64)) as *const u32).read_unaligned();
				v1441 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v104, v1440);
				v1443 = (((v1441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v1439, v1443);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `kill_rank`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d5a19a8bdac58ed(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = ibbfaa0350b720d3c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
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

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7d9a99418cd66fb1(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i0f10851b0ba79cd3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7dab36f93cd87b18(cx: Cx) {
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
	id4a144175c3dcfe1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7db693f06d2d0851(cx: Cx) {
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
	iff34a1f8a20576ed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_is_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7dbb8a661b0bcf61(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

