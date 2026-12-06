//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_tape_number`, called.
pub(super) unsafe extern "C" fn iaadb6cf2548c3906(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i1e88da277d5705ad(cx, fp.wrapping_add(1536), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = iab91e9f6f553e845(cx, fp.wrapping_add(1536), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i4faae2f116ad83b7(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, v20, a3[0], a3[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `enc_rel`, called.
pub(super) unsafe extern "C" fn iaaddf0f87b8de2b2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `same_cols`, called.
pub(super) unsafe extern "C" fn iaaf34895246985b9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: u32;
	'b5: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			'b7: {
				if ((0u32 < a5)) {
					(v25, v26, v27, v28) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v29 = { let c0: R<2> = splat(a1 as u32); let c1: R<2> = splat(v26 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(7680), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a2[0], a2[1], c1[0], c1[1]) };
						v30 = ie1691c7da75cbff1(cx, fp.wrapping_add(7680), v25[0], v25[1], a3, a4[0], a4[1], v26);
						v32 = ne64(v29, v30);
						v33 = and_r(v25, v32);
						v34 = bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v27);
						v35 = orr_r(v28, v33);
						v36 = bic_r(v25, v35);
						v37 = any(&v36);
						if v37 {
							v46 = v26.wrapping_add(1u32);
							if v37 {
								if ((v46 < a5)) {
									(v25, v26, v27, v28) = (v36, v46, v34, v35);
									continue 'l6;
								} else {
									(v39, v40) = (v35, v34);
									break 'b7;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b7;
							}
						} else {
							(v39, v40) = (v35, v34);
							break 'b7;
						}
					}
				} else {
					(v39, v40) = (v9, splat(if v12 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
			v23 = v42;
			break 'b5;
		} else {
			v21 = ib7eb100ed1f20050(cx, fp.wrapping_add(0), v2[0], v2[1], v13, a1, a2[0], a2[1], a3, a4[0], a4[1], a5);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_source_write_inner`, called.
pub(super) unsafe extern "C" fn iab1bf8189760823b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v13: R<2>;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: R<2>;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v264: R<2>;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u64;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v304: R<2>;
	v13 = k;
	v55 = 0u32;
	v57 = 0u64;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(27136), v13[0], v13[1]);
	v67 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i21caf6f2fed31640(cx, fp.wrapping_add(27136), v13[0], v13[1], a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27136), v13[0], v13[1], v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v102 = (fp as u64).wrapping_add(19712);
			v103 = v78.wrapping_add(24u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v104);
			v107 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v108 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v107);
			v110 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v112 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v114 = (((v78.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v115 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v13[0], v13[1], v64, v114);
			v116 = (fp as u64).wrapping_add(21504);
			i18dec6e21a19207b(cx, fp.wrapping_add(27136), v13[0], v13[1], v78, v105, v108, 8u32, v110, v112, v115);
			v118 = (fp as u64).wrapping_add(30720);
			core::ptr::copy((v118 as u64) as *const u8, (v102 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v128 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v13, v130);
			v132 = bic_r(v13, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v132[0], v132[1], v64, v136);
				v139 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v132[0], v132[1], v64, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v81 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v78.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v156[0], v156[1], v64, v161);
					v163 = { let c0: R<4> = splat64(v137 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(27136), v156[0], v156[1], c0[0], c0[1], c0[2], c0[3], v162, v140, v123[0], v123[1], v150, 1u32) };
					v165 = ceq_r(v163, splat(4294967295u32 as u32));
					v166 = and_r(v156, v165);
					v167 = orr_r(v155, v166);
					v168 = bic_r(v156, v167);
					v169 = any(&v168);
					if v169 {
						'b16: {
							v172 = { let c0: R<4> = splat64(v137 as u64); i854c4450b3257660(cx, fp.wrapping_add(27136), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], v140, v123[0], v123[1], v150) };
							v173 = v172;
							v174 = and_r(v168, v173);
							v175 = bic_r(v168, v173);
							v176 = any(&v174);
							if v176 {
								v180 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v181 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v180);
								v184 = v181;
								break 'b16;
							} else {
								v184 = v57;
								break 'b16;
							}
						}
						'b19: {
							v185 = any(&v175);
							if v185 {
								v188 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v189 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v188);
								v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
								v193 = v190;
								break 'b19;
							} else {
								v193 = splat64(v184 as u64);
								break 'b19;
							}
						}
						'b22: {
							v194 = and_r(v149, splat(268435455u32 as u32));
							v195 = v78.wrapping_add(8u64);
							v196 = (((v195 as u64)) as *const u32).read_unaligned();
							v197 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v196);
							v198 = v78.wrapping_add(12u64);
							v199 = (((v198 as u64)) as *const u32).read_unaligned();
							v200 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v199);
							v201 = (((v160 as u64)) as *const u32).read_unaligned();
							v202 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v201);
							v203 = (((v103 as u64)) as *const u32).read_unaligned();
							v204 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v168[0], v168[1], v64, v203);
							v205 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v197 as u64); i32386a36af438fbe(cx, fp.wrapping_add(27136), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v200, v202, v204, v102, v140, v123[0], v123[1], v163[0], v163[1], 1u32) };
							if v176 {
								v207 = (((v195 as u64)) as *const u32).read_unaligned();
								v208 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v207);
								v209 = (((v198 as u64)) as *const u32).read_unaligned();
								v210 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v209);
								v211 = (((v160 as u64)) as *const u32).read_unaligned();
								v212 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v211);
								v213 = (((v103 as u64)) as *const u32).read_unaligned();
								v214 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v213);
								v216 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v217 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v174[0], v174[1], v64, v216);
								v218 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v208 as u64); i17df410f2777a3b7(cx, fp.wrapping_add(27136), v174[0], v174[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v210, v212, v214, v102, v140, v123[0], v123[1], v163[0], v163[1], 1u32, v217, v194[0], v194[1]) };
								v221 = v218;
								break 'b22;
							} else {
								v221 = splat(v55 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v185 {
								v223 = (((v195 as u64)) as *const u32).read_unaligned();
								v224 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v223);
								v225 = (((v198 as u64)) as *const u32).read_unaligned();
								v226 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v225);
								v227 = (((v160 as u64)) as *const u32).read_unaligned();
								v228 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v227);
								v229 = (((v103 as u64)) as *const u32).read_unaligned();
								v230 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v229);
								v232 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v233 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v175[0], v175[1], v64, v232);
								v234 = { let c0: R<4> = splat64(v64 as u64); let c1: R<4> = splat64(v224 as u64); i17df410f2777a3b7(cx, fp.wrapping_add(27136), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], v137, c1[0], c1[1], c1[2], c1[3], v226, v228, v230, v102, v140, v123[0], v123[1], v163[0], v163[1], 1u32, v233, v194[0], v194[1]) };
								v235 = bsl_r(v175, v234, v221);
								v238 = v235;
								break 'b25;
							} else {
								v238 = v221;
								break 'b25;
							}
						}
						v239 = add_r(v194, v238);
						(v241, v242) = (v168, v239);
						'l26: loop {
							'b31: {
								v243 = any(&v241);
								if v243 {
									v254 = clt_r(v242, add_r(v194, v205));
									v255 = and_r(v241, v254);
									v256 = any(&v255);
									if v256 {
										ic540c2343c6ee2da(cx, fp.wrapping_add(27136), v255[0], v255[1], v193[0], v193[1], v193[2], v193[3], v242[0], v242[1]);
										v260 = bic_r(v255, v167);
										v261 = any(&v260);
										if v261 {
											v264 = add_r(v242, splat(1u32 as u32));
											(v241, v242) = (v260, v264);
											continue 'l26;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							'b38: {
								v245 = ceq_r(v172, R([vdupq_n_u32(0); 2]));
								v247 = and_r(v245, cne_r(v238, splat(0u32 as u32)));
								v248 = v247;
								v249 = and_r(v168, v248);
								v250 = any(&v249);
								if v250 {
									v267 = (((v103 as u64)) as *const u32).read_unaligned();
									v268 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v249[0], v249[1], v64, v267);
									v269 = v268.wrapping_add(328u64);
									v270 = { let a = [(v269 as u64); 8]; let xs = words2(v238); let ys = [0; 8]; let b = bits(&v249); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									v273 = clt_r(add_r(v270, v238), v270);
									v274 = and_r(v249, v273);
									v275 = any(&v274);
									if v275 {
										{ let b = bits(&v274); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										break 'b38;
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
							'b41: {
								if v250 {
									v283 = i17ba2953362a7626(cx, fp.wrapping_add(27136), v249[0], v249[1], v137, v163[0], v163[1]);
									v284 = bsl_r(v249, v283, v247);
									v287 = v284;
									break 'b41;
								} else {
									v287 = v247;
									break 'b41;
								}
							}
							v288 = v287;
							v289 = and_r(v168, v288);
							v290 = any(&v289);
							if v290 {
								v292 = (((v103 as u64)) as *const u32).read_unaligned();
								v293 = ifb64803d849ff25c(cx, fp.wrapping_add(27136), v289[0], v289[1], v64, v292);
								v294 = v293.wrapping_add(376u64);
								v295 = { let a = [(v294 as u64); 8]; let xs = words2(v238); let ys = [0; 8]; let b = bits(&v289); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v298 = clt_r(add_r(v295, v238), v295);
								v299 = and_r(v289, v298);
								v300 = any(&v299);
								if v300 {
									{ let b = bits(&v299); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v294.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `delta_guard_inner`, called.
pub(super) unsafe extern "C" fn iab282289a2346f01(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a24_0: uint32x4_t, a24_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a24 = R([a24_0, a24_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as u64);
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
	let mut v5: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: u32;
	let mut v165: u32;
	let mut v179: u32;
	let mut v187: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (fp as u64).wrapping_add(7680);
		v78 = (fp as u64).wrapping_add(13312);
		id3bb7cbe789d779e(cx, fp.wrapping_add(21504), v74[0], v74[1]);
		v80 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v74[0], v74[1], v77, v48);
		v84 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						'b20: {
							v127 = v83.wrapping_add(320u64);
							v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
							v137 = (((v135 != 0u32)) as i32);
							if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) {
								v145 = bsl_r(v124, splat(if false { u32::MAX } else { 0 }), v105);
								v148 = v145;
								break 'b20;
							} else {
								v148 = v105;
								break 'b20;
							}
						}
						v149 = bic_r(v124, v73);
						v150 = any(&v149);
						if v150 {
							v152 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v149, v152, v148);
							continue 'l3;
						} else {
							v108 = v148;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v157 = 0u32;
						'l21: loop {
							'b27: {
								if v113 {
									v165 = 0u32;
									'l26: loop {
										(((a2.wrapping_add((((v157.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v165) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v179 = v165.wrapping_add(1u32);
											if v113 {
												if ((v179 < 32u32)) {
													v165 = v179;
													continue 'l26;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							}
							if v113 {
								v187 = v157.wrapping_add(1u32);
								if v113 {
									if ((v187 < v70)) {
										v157 = v187;
										continue 'l21;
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
	} else {
		return ;
	}
}

/// `ic_get`, called.
pub(super) unsafe extern "C" fn iab69d4b15b0481b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v17: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v123: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<4>;
	let mut v379: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v427: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<4>;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v471: R<4>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = if2266261b7333192(cx, fp.wrapping_add(4096), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3]);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<2, 4>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<2, 4>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 2]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
						v87 = shrv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 2]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R(core::array::from_fn(|r| vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1))));
											v175 = i7093bf105616a5fd(cx, fp.wrapping_add(4096), v169[0], v169[1], a0[0], a0[1], a0[2], a0[3], v174[0], v174[1]);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = if2266261b7333192(cx, fp.wrapping_add(4096), v125[0], v125[1], a0[0], a0[1], a0[2], a0[3]);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 2]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<2, 4>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<2, 4>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 2]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v154 = shrv64(v148, and_r(lo::<2, 4>(cat_w(v144, R([vdupq_n_u32(0); 2]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 2]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = if2266261b7333192(cx, fp.wrapping_add(4096), v193[0], v193[1], a0[0], a0[1], a0[2], a0[3]);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 2]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 2]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<2, 4>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<2, 4>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 2]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
										v228 = shrv64(v222, and_r(lo::<2, 4>(cat_w(v218, R([vdupq_n_u32(0); 2]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<2, 4>(v243)), R([vdupq_n_u32(0); 2])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v251 = shl64(mul64(v247, sar64(v243, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v255 = add64(v42, add64(v251, shr64(v246, (16u64 as u32) % 64)));
								v257 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v258 = add64(v255, v257);
								v261 = bsl_w(v187, add64(v258, v238), v116);
								v262 = orr_r(v115, v187);
								(v197, v198) = (v262, v261);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v265 = ceq_r(v36, splat(4u32 as u32));
								v266 = and_r(v199, v265);
								v267 = any(&v266);
								if v267 {
									v270 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v266[0], v266[1], a0[0], a0[1], a0[2], a0[3]);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 2]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 2]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 2]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<2, 4>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<2, 4>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64_o(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 2]))), v266);
									v307 = lda_u64_o(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v309 = shrv64(v303, and_r(lo::<2, 4>(cat_w(v299, R([vdupq_n_u32(0); 2]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 2]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 2]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<2, 4>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64_o(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 2]))), v266);
									v340 = lda_u64_o(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v342 = shrv64(v336, and_r(lo::<2, 4>(cat_w(v332, R([vdupq_n_u32(0); 2]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 2]))), splat(63)))), v328);
									v350 = lo::<2, 4>(and_r(v348, splat64(127u64 as u64)));
									v351 = if2266261b7333192(cx, fp.wrapping_add(4096), v266[0], v266[1], a0[0], a0[1], a0[2], a0[3]);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 2]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<2, 4>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<2, 4>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64_o(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 2]))), v266);
									v379 = lda_u64_o(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v381 = shrv64(v375, and_r(lo::<2, 4>(cat_w(v371, R([vdupq_n_u32(0); 2]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 2]))), splat(63)))), v367);
									v389 = add64(v42, v315);
									v392 = bsl_w(v266, add64(v389, v387), v198);
									v393 = orr_r(v197, v266);
									(v396, v397) = (v393, v392);
									break 'b32;
								} else {
									(v396, v397) = (v197, v198);
									break 'b32;
								}
							}
							v398 = bic_r(v199, v396);
							v399 = any(&v398);
							if v399 {
								v401 = if2266261b7333192(cx, fp.wrapping_add(4096), v398[0], v398[1], a0[0], a0[1], a0[2], a0[3]);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 2]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<2, 4>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<2, 4>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64_o(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 2]))), v398);
								v427 = lda_u64_o(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v429 = shrv64(v423, and_r(lo::<2, 4>(cat_w(v419, R([vdupq_n_u32(0); 2]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
								v436 = iff154f27b436fcf9(cx, fp.wrapping_add(4096), v398[0], v398[1], a0[0], a0[1], a0[2], a0[3]);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<2, 4>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<2, 4>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64_o(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 2]))), v398);
								v460 = lda_u64_o(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v462 = shrv64(v456, and_r(lo::<2, 4>(cat_w(v452, R([vdupq_n_u32(0); 2]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 2]))), splat(63)))), v448)), v397);
								v51 = v471;
								break 'b5;
							} else {
								v51 = v397;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = i146554cd796ed154(cx, fp.wrapping_add(0), v17[0], v17[1], v29, a1[0], a1[1]);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `clif_f16_number`, called.
pub(super) unsafe extern "C" fn iab91e9f6f553e845(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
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
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = { let c0: R<2> = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))); if852c4e8c434f322(cx, fp.wrapping_add(2560), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 0u32, c0[0], c0[1]) };
			v32 = { let c0: R<2> = and_r(a3, splat(1023u32 as u32)); idb86b833c9d4c261(cx, fp.wrapping_add(4608), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v30[0], v30[1], c0[0], c0[1], 1u32) };
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = ide3744e9546e8a73(cx, fp.wrapping_add(2560), v42[0], v42[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 0u32, a3[0], a3[1]);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = i8e0cb05303f0fa22(cx, fp.wrapping_add(0), v2[0], v2[1], v13, v17, v22, a3[0], a3[1]);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn iabec4a3b9d57be28(cx: Cx) {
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
	id2286ae1aabb451c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn iac0bfa9914fa17bd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v291: u64;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: R<2>;
	let mut v333: R<2>;
	let mut v334: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v342: bool;
	let mut v398: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: bool;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v410: bool;
	let mut v406: u64;
	let mut v407: u32;
	let mut v408: bool;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v357: u64;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v362: R<2>;
	let mut v413: R<2>;
	let mut v191: bool;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v374: R<4>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v435: R<4>;
	let mut v437: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v445: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v395: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v493: bool;
	let mut v544: u64;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v555: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v273: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v558: R<4>;
	let mut v560: R<4>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v556: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v572: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v590: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v541: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v652: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v667: R<4>;
	let mut v669: R<4>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v677: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v692: bool;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v801: R<2>;
	let mut v802: u32;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v635: R<2>;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v707: R<4>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v806: bool;
	let mut v721: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v824: R<2>;
	let mut v739: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v837: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v842: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: bool;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v775: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v878: u32;
	let mut v796: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = add_r(a2, splat(4u32 as u32));
		v41 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v38), 1);
		v42 = i05ad92b8f2721b41(cx, fp.wrapping_add(37376), v3[0], v3[1], v33, v41[0], v41[1]);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v49 = add_r(a2, splat(12u32 as u32));
				v51 = add64(splat64(v35 as u64), cat_w(v49, R([vdupq_n_u32(0); 2])));
				v52 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v46, v49), 1);
				v56 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v57 = and_r(v46, v56);
				v58 = any(&v57);
				if v58 {
					'b11: {
						v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v57, v49), 1);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = v37.wrapping_add(324u64);
						v67 = (((v66 as u64)) as *const u32).read_unaligned();
						v71 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v67 as u32), a1), splat(2u32 as u32))));
						v74 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v71), 1);
						v76 = i4dbf1074d6c1d206(cx, fp.wrapping_add(37376), v57[0], v57[1], a0, a1[0], a1[1], v42[0], v42[1], v65[0], v65[1], v74[0], v74[1]);
						v77 = a0.wrapping_add(200u64);
						v78 = i49ccc863f02140de(cx, fp.wrapping_add(37376), v57[0], v57[1], v33, v77, v42[0], v42[1]);
						v80 = ceq_r(v76, splat(4294967295u32 as u32));
						v81 = and_r(v57, v80);
						v82 = any(&v81);
						if v82 {
							'b14: {
								v92 = cne_r(v78, splat(4294967295u32 as u32));
								v93 = and_r(v81, v92);
								v94 = bic_r(v81, v92);
								v95 = any(&v93);
								if v95 {
									v103 = ibbbd33708358d095(cx, fp.wrapping_add(37376), v93[0], v93[1], a0, a1[0], a1[1], a2[0], a2[1], v78[0], v78[1], a3, a4, a5, 0u32);
									v106 = v103;
									break 'b14;
								} else {
									v106 = splat(v15 as u32);
									break 'b14;
								}
							}
							v108 = bsl_r(v81, bsl_r(v94, splat(0u32 as u32), v106), splat(0u32 as u32));
							v109 = orr_r(v45, v81);
							(v98, v99) = (v109, v108);
							break 'b11;
						} else {
							(v98, v99) = (v45, splat(0u32 as u32));
							break 'b11;
						}
					}
					v100 = bic_r(v57, v98);
					v101 = any(&v100);
					if v101 {
						v111 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v100, v49), 1);
						v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32))));
						v121 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v100, v118), 1);
						v122 = ceq_r(v121, splat(4294967295u32 as u32));
						v124 = and_r(v114, v122);
						v125 = and_r(v100, v124);
						v126 = bsl_r(v125, splat(0u32 as u32), v99);
						v127 = orr_r(v98, v125);
						v128 = bic_r(v100, v127);
						v129 = any(&v128);
						if v129 {
							'b31: {
								v132 = v114;
								v133 = and_r(v128, v132);
								v134 = bic_r(v128, v132);
								v135 = any(&v133);
								if v135 {
									v138 = v122;
									v139 = bic_r(v133, v138);
									v140 = any(&v139);
									if v140 {
										v154 = fla((fp as u64).wrapping_add(43264), 80);
										i4ef657b8f2763438(cx, fp.wrapping_add(46592), v139[0], v139[1], a0, v121[0], v121[1]);
										v156 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v139, 80);
										v159 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v160 = bsl_r(v139, v159, splat(0u32 as u32));
										v143 = v160;
										break 'b31;
									} else {
										v143 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v143 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b42: {
								v144 = bsl_r(v134, splat(0u32 as u32), v143);
								v145 = i49ccc863f02140de(cx, fp.wrapping_add(37376), v128[0], v128[1], v33, v77, v42[0], v42[1]);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v49), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v128, v150);
								v152 = any(&v151);
								if v152 {
									v163 = (((v66 as u64)) as *const u32).read_unaligned();
									v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), a1), splat(2u32 as u32))));
									v170 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v167), 1);
									v173 = bsl_r(v151, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v170.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v149);
									v176 = v173;
									break 'b42;
								} else {
									v176 = v149;
									break 'b42;
								}
							}
							v177 = fla((fp as u64).wrapping_add(12544), 368);
							v178 = fla((fp as u64).wrapping_add(24320), 368);
							i75a93c5e99a73ead(cx, fp.wrapping_add(37376), v128[0], v128[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v76[0], v76[1]);
							v180 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v128, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(72192), &v128, 368);
							{ let c0: R<4> = splat64(a0 as u64); i5869af68183b4f48(cx, fp.wrapping_add(37376), v128[0], v128[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v177[0], v177[1], v177[2], v177[3], v42[0], v42[1], v145[0], v145[1]) };
							v184 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v128[0], v128[1], v177[0], v177[1], v177[2], v177[3]);
							(v186, v187, v188, v189, v190) = (v128, v184, v127, splat(0u32 as u32), v126);
							'l47: loop {
								'b59: {
									v191 = any(&v186);
									if v191 {
										v200 = cne_r(v187, splat(4294967295u32 as u32));
										v201 = and_r(v186, v200);
										v202 = any(&v201);
										if v202 {
											'b74: {
												v205 = and_r(v201, v132);
												v206 = any(&v205);
												if v206 {
													'b80: {
														v209 = cge_r(v187, v144);
														v210 = v209;
														v211 = bic_r(v205, v210);
														v212 = any(&v211);
														if v212 {
															v222 = iff242b05ba493820(cx, fp.wrapping_add(37376), v211[0], v211[1], a0, v121[0], v121[1], v187[0], v187[1]);
															v224 = bsl_r(v211, ceq_r(v222, R([vdupq_n_u32(0); 2])), v209);
															v227 = v224;
															break 'b80;
														} else {
															v227 = v209;
															break 'b80;
														}
													}
													v228 = bsl_r(v205, v227, v114);
													v215 = v228;
													break 'b74;
												} else {
													v215 = v114;
													break 'b74;
												}
											}
											'b89: {
												v216 = v215;
												v217 = and_r(v201, v216);
												v218 = bic_r(v201, v217);
												v219 = bic_r(v218, v188);
												v220 = any(&v219);
												if v220 {
													v230 = i3ead2fa2c22a9842(cx, fp.wrapping_add(37376), v219[0], v219[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v76[0], v76[1], v187[0], v187[1]);
													v232 = ceq_r(v230, R([vdupq_n_u32(0); 2]));
													v233 = and_r(v219, v232);
													v234 = orr_r(v217, v233);
													v235 = bic_r(v219, v234);
													v236 = bic_r(v235, v188);
													v237 = any(&v236);
													if v237 {
														'b104: {
															v246 = cne_r(v145, splat(4294967295u32 as u32));
															v247 = v246;
															v248 = and_r(v236, v247);
															v249 = any(&v248);
															if v249 {
																v252 = i0061827bcb0d812e(cx, fp.wrapping_add(37376), v248[0], v248[1], a0, v33, v77, v42[0], v42[1], v145[0], v145[1], v76[0], v76[1], v187[0], v187[1], v176[0], v176[1]);
																v254 = bsl_r(v248, ceq_r(v252, R([vdupq_n_u32(0); 2])), v246);
																v257 = v254;
																break 'b104;
															} else {
																v257 = v246;
																break 'b104;
															}
														}
														v258 = v257;
														v259 = and_r(v236, v258);
														v260 = orr_r(v234, v259);
														v261 = bic_r(v236, v260);
														v262 = bic_r(v261, v188);
														v263 = any(&v262);
														if v263 {
															v265 = { let c0: R<2> = splat((1i64 as i32) as u32); i86c478eee8c49f87(cx, fp.wrapping_add(37376), v262[0], v262[1], a0, a1[0], a1[1], a2[0], a2[1], v187[0], v187[1], c0[0], c0[1], a4, a5, v189[0], v189[1]) };
															v266 = bsl_r(v262, v265, v189);
															if a3 {
																v269 = bsl_r(v262, v265, v190);
																v270 = orr_r(v188, v262);
																(v240, v241, v242) = (v270, v266, v269);
																break 'b89;
															} else {
																(v240, v241, v242) = (v188, v266, v190);
																break 'b89;
															}
														} else {
															(v240, v241, v242) = (v188, v189, v190);
															break 'b89;
														}
													} else {
														(v240, v241, v242) = (v188, v189, v190);
														break 'b89;
													}
												} else {
													(v240, v241, v242) = (v188, v189, v190);
													break 'b89;
												}
											}
											v243 = bic_r(v201, v240);
											v244 = any(&v243);
											if v244 {
												v273 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v243[0], v243[1], v177[0], v177[1], v177[2], v177[3]);
												(v186, v187, v188, v189, v190) = (v243, v273, v240, v241, v242);
												continue 'l47;
											} else {
												(v193, v194, v195) = (v240, v241, v242);
												break 'b59;
											}
										} else {
											(v193, v194, v195) = (v188, v189, v190);
											break 'b59;
										}
									} else {
										(v193, v194, v195) = (v188, v189, v190);
										break 'b59;
									}
								}
								v196 = bic_r(v128, v193);
								v197 = any(&v196);
								if v197 {
									'b83: {
										v277 = cne_r(v145, splat(4294967295u32 as u32));
										v278 = and_r(v196, v277);
										v279 = bic_r(v196, v277);
										v280 = any(&v278);
										if v280 {
											v283 = i26cd0b05c69718d8(cx, fp.wrapping_add(37376), v278[0], v278[1], a0, a1[0], a1[1], a2[0], a2[1], v145[0], v145[1], a3, a4, a5, v194[0], v194[1]);
											v286 = v283;
											break 'b83;
										} else {
											v286 = splat(v15 as u32);
											break 'b83;
										}
									}
									v288 = bsl_r(v196, bsl_r(v279, v194, v286), v195);
									v289 = orr_r(v193, v196);
									(v85, v86, v87) = (v289, v288, v194);
									break 'b8;
								} else {
									(v85, v86, v87) = (v193, v195, v194);
									break 'b8;
								}
							}
						} else {
							(v85, v86, v87) = (v127, v126, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v85, v86, v87) = (v98, v99, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v85, v86, v87) = (v45, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v88 = bic_r(v46, v85);
			v89 = any(&v88);
			if v89 {
				'b23: {
					v291 = a0.wrapping_add(200u64);
					v292 = i52b53da9651b2c37(cx, fp.wrapping_add(37376), v88[0], v88[1], v33, v291, v42[0], v42[1]);
					v294 = cne_r(v292, splat(4294967295u32 as u32));
					v295 = and_r(v88, v294);
					v296 = any(&v295);
					if v296 {
						v299 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v291 as u64) as *const u8, (v299 as u64) as *mut u8, 56);
						v301 = (fp as u64).wrapping_add(37384);
						v302 = (((v301 as u64)) as *const u64).read_unaligned();
						v304 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v292));
						v307 = ldg_u32_o((0u64.wrapping_add((v302 as u64))) as *const u8, ix_on(v295, v304), 1);
						v308 = i737ba284632ba81a(cx, fp.wrapping_add(37376), v295[0], v295[1], v291, v292[0], v292[1]);
						v310 = cge_r(v307, v308);
						v311 = and_r(v295, v310);
						v312 = bsl_r(v311, splat(0u32 as u32), v86);
						v313 = orr_r(v85, v311);
						v314 = bic_r(v295, v313);
						v315 = any(&v314);
						if v315 {
							v324 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v291 as u64) as *const u8, (v324 as u64) as *mut u8, 56);
							v326 = (((v324 as u64)) as *const u64).read_unaligned();
							v327 = (fp as u64).wrapping_add(43040);
							v328 = (((v327 as u64)) as *const u32).read_unaligned();
							v329 = add_r(splat(v328 as u32), v292);
							v333 = ldg_u32_o((0u64.wrapping_add((v326 as u64))) as *const u8, ix_on(v314, v329), 4);
							v334 = i6da35f13e2c95b6a(cx, fp.wrapping_add(45568), v314[0], v314[1], a0, v333[0], v333[1]);
							(v337, v338, v339, v340, v341) = (v314, v307, v313, v87, v312);
							'l26: loop {
								'b40: {
									v342 = any(&v337);
									if v342 {
										v352 = clt_r(v338, v308);
										v353 = and_r(v337, v352);
										v354 = any(&v353);
										if v354 {
											'b48: {
												v357 = i8de33ad058794304(cx, fp.wrapping_add(37376), v353[0], v353[1], a0);
												if ((v357 != 0u64)) {
													{ let b = bits(&v353); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v357.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v365 = { let c0: R<4> = splat64(a0 as u64); i05d2e6cbb6514748(cx, fp.wrapping_add(37376), v353[0], v353[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v334[0], v334[1], v334[2], v334[3], v338[0], v338[1]) };
												v367 = ceq_r(v365, R([vdupq_n_u32(0); 2]));
												v368 = and_r(v353, v367);
												v369 = bic_r(v353, v368);
												v370 = bic_r(v369, v339);
												v371 = any(&v370);
												if v371 {
													v374 = lda_u64(add64(v334, splat64(600u64 as u64)), v370);
													v380 = lda_u32(add64(v334, add64(v374, cat_w(mul_r(splat(4u32 as u32), v338), R([vdupq_n_u32(0); 2])))), v370);
													v381 = i86c478eee8c49f87(cx, fp.wrapping_add(37376), v370[0], v370[1], a0, a1[0], a1[1], a2[0], a2[1], v338[0], v338[1], v380[0], v380[1], a4, a5, v340[0], v340[1]);
													v382 = bsl_r(v370, v381, v340);
													if a3 {
														v391 = bsl_r(v370, v381, v341);
														v392 = orr_r(v339, v370);
														(v385, v386, v387) = (v392, v382, v391);
														break 'b62;
													} else {
														(v385, v386, v387) = (v339, v382, v341);
														break 'b62;
													}
												} else {
													(v385, v386, v387) = (v339, v340, v341);
													break 'b62;
												}
											}
											v388 = bic_r(v353, v385);
											v389 = any(&v388);
											if v389 {
												v395 = add_r(v338, splat(1u32 as u32));
												(v337, v338, v339, v340, v341) = (v388, v395, v385, v386, v387);
												continue 'l26;
											} else {
												(v344, v345, v346) = (v385, v386, v387);
												break 'b40;
											}
										} else {
											(v344, v345, v346) = (v339, v340, v341);
											break 'b40;
										}
									} else {
										(v344, v345, v346) = (v339, v340, v341);
										break 'b40;
									}
								}
								v347 = bic_r(v314, v344);
								v348 = bsl_r(v347, v345, v346);
								v349 = orr_r(v344, v347);
								(v318, v319, v320) = (v349, v348, v345);
								break 'b23;
							}
						} else {
							(v318, v319, v320) = (v313, v312, v87);
							break 'b23;
						}
					} else {
						(v318, v319, v320) = (v85, v86, v87);
						break 'b23;
					}
				}
				v321 = bic_r(v88, v318);
				v322 = any(&v321);
				if v322 {
					'b41: {
						v398 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v291 as u64) as *const u8, (v398 as u64) as *mut u8, 56);
						v400 = (fp as u64).wrapping_add(37416);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = (v401 <= 1u32);
						if v402 {
							v410 = v402;
							break 'b41;
						} else {
							v406 = (fp as u64).wrapping_add(37420);
							v407 = (((v406 as u64)) as *const u32).read_unaligned();
							v408 = (v407 == 2u32);
							v410 = v408;
							break 'b41;
						}
					}
					if ((!v410)) {
						v413 = bsl_r(v321, splat(0u32 as u32), v319);
						v61 = v413;
						break 'b5;
					} else {
						if v322 {
							'b63: {
								v416 = mul_r(splat(8u32 as u32), v42);
								v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v416, splat(2u32 as u32))));
								v422 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v321, v419), 1);
								v425 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v416, splat(3u32 as u32))));
								v428 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v321, v425), 1);
								v429 = ceq_r(v422, splat(4294967295u32 as u32));
								v430 = v429;
								v431 = bic_r(v321, v430);
								v432 = any(&v431);
								if v432 {
									v435 = fla((fp as u64).wrapping_add(43264), 80);
									i4ef657b8f2763438(cx, fp.wrapping_add(46592), v431[0], v431[1], a0, v422[0], v422[1]);
									v437 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v431, 80);
									v440 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v441 = bsl_r(v431, v440, splat(0u32 as u32));
									v444 = v441;
									break 'b63;
								} else {
									v444 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v445 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v321, v49), 1);
								v449 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v445.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v450 = bic_r(v321, v449);
								v452 = bsl_r(v450, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v453 = i8c0021e1857191af(cx, fp.wrapping_add(37376), v321[0], v321[1], a0, a1[0], a1[1]);
								v454 = v452;
								v455 = i5dcbc90011bfcb4e(cx, fp.wrapping_add(37376), v321[0], v321[1], v291, v454[0], v454[1], v453[0], v453[1]);
								v456 = sub_r(R([vdupq_n_u32(0); 2]), v454);
								v457 = i5dcbc90011bfcb4e(cx, fp.wrapping_add(37376), v321[0], v321[1], v291, v456[0], v456[1], v453[0], v453[1]);
								v459 = ceq_r(v428, splat(4294967295u32 as u32));
								v460 = and_r(v321, v459);
								v461 = any(&v460);
								if v461 {
									v465 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 2])));
									v466 = and_r(v460, v465);
									v467 = bsl_r(v466, splat(0u32 as u32), v319);
									v468 = orr_r(v318, v466);
									v469 = bic_r(v460, v468);
									v470 = any(&v469);
									if v470 {
										v479 = fla((fp as u64).wrapping_add(12800), 368);
										v480 = fla((fp as u64).wrapping_add(24576), 368);
										i96dfc4286e812e5a(cx, fp.wrapping_add(37376), v469[0], v469[1], a0, v422[0], v422[1]);
										v482 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v469, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(55296), &v469, 368);
										v485 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v469[0], v469[1], v479[0], v479[1], v479[2], v479[3]);
										(v488, v489, v490, v491, v492) = (v469, v485, v468, v320, v467);
										'l84: loop {
											'b100: {
												v493 = any(&v488);
												if v493 {
													v503 = cne_r(v489, splat(4294967295u32 as u32));
													v504 = and_r(v488, v503);
													v505 = any(&v504);
													if v505 {
														'b110: {
															v508 = i3ead2fa2c22a9842(cx, fp.wrapping_add(37376), v504[0], v504[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v422[0], v422[1], v489[0], v489[1]);
															v509 = ceq_r(v508, R([vdupq_n_u32(0); 2]));
															v510 = v509;
															v511 = bic_r(v504, v510);
															v512 = any(&v511);
															if v512 {
																v515 = iea9792c08335133e(cx, fp.wrapping_add(37376), v511[0], v511[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v489[0], v489[1], (-1i64 as i32));
																v517 = bsl_r(v511, ceq_r(v515, R([vdupq_n_u32(0); 2])), v509);
																v520 = v517;
																break 'b110;
															} else {
																v520 = v509;
																break 'b110;
															}
														}
														'b122: {
															v521 = v520;
															v522 = and_r(v504, v521);
															v523 = bic_r(v504, v522);
															v524 = bic_r(v523, v490);
															v525 = any(&v524);
															if v525 {
																v527 = i86c478eee8c49f87(cx, fp.wrapping_add(37376), v524[0], v524[1], a0, a1[0], a1[1], a2[0], a2[1], v489[0], v489[1], v456[0], v456[1], a4, a5, v491[0], v491[1]);
																v528 = bsl_r(v524, v527, v491);
																if a3 {
																	v537 = bsl_r(v524, v527, v492);
																	v538 = orr_r(v490, v524);
																	(v531, v532, v533) = (v538, v528, v537);
																	break 'b122;
																} else {
																	(v531, v532, v533) = (v490, v528, v492);
																	break 'b122;
																}
															} else {
																(v531, v532, v533) = (v490, v491, v492);
																break 'b122;
															}
														}
														v534 = bic_r(v504, v531);
														v535 = any(&v534);
														if v535 {
															v541 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v534[0], v534[1], v479[0], v479[1], v479[2], v479[3]);
															(v488, v489, v490, v491, v492) = (v534, v541, v531, v532, v533);
															continue 'l84;
														} else {
															(v495, v496, v497) = (v531, v532, v533);
															break 'b100;
														}
													} else {
														(v495, v496, v497) = (v490, v491, v492);
														break 'b100;
													}
												} else {
													(v495, v496, v497) = (v490, v491, v492);
													break 'b100;
												}
											}
											v498 = bic_r(v469, v495);
											v499 = bsl_r(v498, v496, v497);
											v500 = orr_r(v495, v498);
											(v473, v474, v475) = (v500, v496, v499);
											break 'b79;
										}
									} else {
										(v473, v474, v475) = (v468, v320, v467);
										break 'b79;
									}
								} else {
									(v473, v474, v475) = (v318, v320, v319);
									break 'b79;
								}
							}
							v476 = bic_r(v321, v473);
							v477 = any(&v476);
							if v477 {
								'b103: {
									v544 = i8de33ad058794304(cx, fp.wrapping_add(37376), v476[0], v476[1], a0);
									v545 = v455;
									v546 = and_r(v476, v545);
									v547 = bic_r(v476, v545);
									v548 = any(&v546);
									if v548 {
										v551 = bic_r(v546, v459);
										v552 = any(&v551);
										if v552 {
											v558 = fla((fp as u64).wrapping_add(43264), 80);
											i4ef657b8f2763438(cx, fp.wrapping_add(46592), v551[0], v551[1], a0, v428[0], v428[1]);
											v560 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v551, 80);
											v563 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v564 = bsl_r(v551, v563, splat(0u32 as u32));
											v555 = v564;
											break 'b103;
										} else {
											v555 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v555 = splat(v15 as u32);
										break 'b103;
									}
								}
								v556 = bsl_r(v547, v444, v555);
								(v567, v568, v569, v570, v571) = (v476, v444, v473, v474, v475);
								'l107: loop {
									'b119: {
										v572 = any(&v567);
										if v572 {
											v581 = clt_r(v568, v556);
											v582 = and_r(v567, v581);
											v583 = any(&v582);
											if v583 {
												'b129: {
													if ((v544 != 0u64)) {
														{ let b = bits(&v582); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v593 = iff242b05ba493820(cx, fp.wrapping_add(37376), v582[0], v582[1], a0, v428[0], v428[1], v568[0], v568[1]);
													v594 = ceq_r(v593, R([vdupq_n_u32(0); 2]));
													v595 = v594;
													v596 = bic_r(v582, v595);
													v597 = any(&v596);
													if v597 {
														v599 = i3ead2fa2c22a9842(cx, fp.wrapping_add(37376), v596[0], v596[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v428[0], v428[1], v568[0], v568[1]);
														v601 = bsl_r(v596, ceq_r(v599, R([vdupq_n_u32(0); 2])), v594);
														v604 = v601;
														break 'b135;
													} else {
														v604 = v594;
														break 'b135;
													}
												}
												'b143: {
													v605 = v604;
													v606 = bic_r(v582, v605);
													v607 = any(&v606);
													if v607 {
														v609 = iea9792c08335133e(cx, fp.wrapping_add(37376), v606[0], v606[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v568[0], v568[1], (1i64 as i32));
														v611 = bsl_r(v606, ceq_r(v609, R([vdupq_n_u32(0); 2])), v604);
														v614 = v611;
														break 'b143;
													} else {
														v614 = v604;
														break 'b143;
													}
												}
												'b152: {
													v615 = v614;
													v616 = and_r(v582, v615);
													v617 = bic_r(v582, v616);
													v618 = bic_r(v617, v569);
													v619 = any(&v618);
													if v619 {
														v621 = i86c478eee8c49f87(cx, fp.wrapping_add(37376), v618[0], v618[1], a0, a1[0], a1[1], a2[0], a2[1], v568[0], v568[1], v454[0], v454[1], a4, a5, v570[0], v570[1]);
														v622 = bsl_r(v618, v621, v570);
														if a3 {
															v631 = bsl_r(v618, v621, v571);
															v632 = orr_r(v569, v618);
															(v625, v626, v627) = (v632, v622, v631);
															break 'b152;
														} else {
															(v625, v626, v627) = (v569, v622, v571);
															break 'b152;
														}
													} else {
														(v625, v626, v627) = (v569, v570, v571);
														break 'b152;
													}
												}
												v628 = bic_r(v582, v625);
												v629 = any(&v628);
												if v629 {
													v635 = add_r(v568, splat(1u32 as u32));
													(v567, v568, v569, v570, v571) = (v628, v635, v625, v626, v627);
													continue 'l107;
												} else {
													(v574, v575, v576) = (v625, v626, v627);
													break 'b119;
												}
											} else {
												(v574, v575, v576) = (v569, v570, v571);
												break 'b119;
											}
										} else {
											(v574, v575, v576) = (v569, v570, v571);
											break 'b119;
										}
									}
									v577 = bic_r(v476, v574);
									v578 = any(&v577);
									if v578 {
										v640 = orr_r(v429, ceq_r(v457, R([vdupq_n_u32(0); 2])));
										v641 = and_r(v577, v640);
										v642 = bsl_r(v641, v575, v576);
										v643 = orr_r(v574, v641);
										v644 = bic_r(v577, v643);
										v645 = any(&v644);
										if v645 {
											(v650, v651) = (v644, v428);
											'l134: loop {
												'b142: {
													v652 = any(&v650);
													if v652 {
														v659 = cne_r(v651, splat(4294967295u32 as u32));
														v662 = and_r(v659, cne_r(v651, v422));
														v663 = and_r(v650, v662);
														v664 = any(&v663);
														if v664 {
															v667 = fla((fp as u64).wrapping_add(13312), 80);
															i4ef657b8f2763438(cx, fp.wrapping_add(37376), v663[0], v663[1], a0, v651[0], v651[1]);
															v669 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v663, 80);
															v672 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v673 = bsl_r(v663, v672, v651);
															v674 = bic_r(v663, v643);
															(v650, v651) = (v674, v673);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v655 = ceq_r(v651, v422);
													v656 = and_r(v644, v655);
													v657 = any(&v656);
													if v657 {
														v677 = bsl_r(v656, v428, v651);
														(v686, v687, v688, v689, v690, v691) = (v656, v677, splat(v15 as u32), v643, v575, v642);
														'l148: loop {
															'b161: {
																v692 = any(&v686);
																if v692 {
																	v699 = cne_r(v687, v422);
																	v700 = and_r(v686, v699);
																	v701 = any(&v700);
																	if v701 {
																		v704 = fla((fp as u64).wrapping_add(13312), 80);
																		v705 = fla((fp as u64).wrapping_add(15872), 80);
																		i4ef657b8f2763438(cx, fp.wrapping_add(37376), v700[0], v700[1], a0, v687[0], v687[1]);
																		v707 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v700, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v700, 80);
																		v711 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v712 = bsl_r(v700, v711, v688);
																		v713 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v700[0], v700[1], v704[0], v704[1], v704[2], v704[3]);
																		(v716, v717, v718, v719, v720) = (v700, 0u32, v689, v690, v691);
																		'l163: loop {
																			'b173: {
																				v721 = any(&v716);
																				if v721 {
																					v730 = clt_r(splat(v717 as u32), v713);
																					v731 = and_r(v716, v730);
																					v732 = any(&v731);
																					if v732 {
																						'b179: {
																							if ((v544 != 0u64)) {
																								{ let b = bits(&v731); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v742 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v717 as u32); i27a832482efbf7e2(cx, fp.wrapping_add(37376), v731[0], v731[1], c0[0], c0[1], c0[2], c0[3], v704[0], v704[1], v704[2], v704[3], c1[0], c1[1]) };
																							v743 = ceq_r(v742, splat(4294967295u32 as u32));
																							v745 = orr_r(v743, cge_r(v742, v444));
																							v746 = v745;
																							v747 = bic_r(v731, v746);
																							v748 = any(&v747);
																							if v748 {
																								v750 = iff242b05ba493820(cx, fp.wrapping_add(37376), v747[0], v747[1], a0, v712[0], v712[1], v742[0], v742[1]);
																								v752 = bsl_r(v747, ceq_r(v750, R([vdupq_n_u32(0); 2])), v745);
																								v755 = v752;
																								break 'b185;
																							} else {
																								v755 = v745;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v756 = v755;
																							v757 = bic_r(v731, v756);
																							v758 = any(&v757);
																							if v758 {
																								v760 = i3ead2fa2c22a9842(cx, fp.wrapping_add(37376), v757[0], v757[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v422[0], v422[1], v742[0], v742[1]);
																								v762 = bsl_r(v757, ceq_r(v760, R([vdupq_n_u32(0); 2])), v755);
																								v765 = v762;
																								break 'b191;
																							} else {
																								v765 = v755;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v766 = v765;
																							v767 = bic_r(v731, v766);
																							v768 = any(&v767);
																							if v768 {
																								v770 = iea9792c08335133e(cx, fp.wrapping_add(37376), v767[0], v767[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v742[0], v742[1], (-1i64 as i32));
																								v772 = bsl_r(v767, ceq_r(v770, R([vdupq_n_u32(0); 2])), v765);
																								v775 = v772;
																								break 'b197;
																							} else {
																								v775 = v765;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v776 = v775;
																							v777 = and_r(v731, v776);
																							v778 = bic_r(v731, v777);
																							v779 = bic_r(v778, v718);
																							v780 = any(&v779);
																							if v780 {
																								v782 = i86c478eee8c49f87(cx, fp.wrapping_add(37376), v779[0], v779[1], a0, a1[0], a1[1], a2[0], a2[1], v742[0], v742[1], v456[0], v456[1], a4, a5, v719[0], v719[1]);
																								v783 = bsl_r(v779, v782, v719);
																								if a3 {
																									v792 = bsl_r(v779, v782, v720);
																									v793 = orr_r(v718, v779);
																									(v786, v787, v788) = (v793, v783, v792);
																									break 'b207;
																								} else {
																									(v786, v787, v788) = (v718, v783, v720);
																									break 'b207;
																								}
																							} else {
																								(v786, v787, v788) = (v718, v719, v720);
																								break 'b207;
																							}
																						}
																						v789 = bic_r(v731, v786);
																						v790 = any(&v789);
																						if v790 {
																							v796 = v717.wrapping_add(1u32);
																							(v716, v717, v718, v719, v720) = (v789, v796, v786, v787, v788);
																							continue 'l163;
																						} else {
																							(v723, v724, v725) = (v786, v787, v788);
																							break 'b173;
																						}
																					} else {
																						(v723, v724, v725) = (v718, v719, v720);
																						break 'b173;
																					}
																				} else {
																					(v723, v724, v725) = (v718, v719, v720);
																					break 'b173;
																				}
																			}
																			v726 = bic_r(v700, v723);
																			v727 = bsl_r(v726, v712, v687);
																			(v686, v687, v688, v689, v690, v691) = (v726, v727, v712, v723, v724, v725);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v694 = bic_r(v656, v689);
															v695 = bsl_r(v694, v690, v691);
															v696 = orr_r(v689, v694);
															(v680, v681, v682) = (v696, v690, v695);
															break 'b149;
														}
													} else {
														(v680, v681, v682) = (v643, v575, v642);
														break 'b149;
													}
												}
												v683 = bic_r(v644, v680);
												v684 = any(&v683);
												if v684 {
													(v801, v802, v803, v804, v805) = (v683, 0u32, v680, v681, v682);
													'l162: loop {
														'b170: {
															v806 = any(&v801);
															if v806 {
																v815 = clt_r(splat(v802 as u32), v444);
																v816 = and_r(v801, v815);
																v817 = any(&v816);
																if v817 {
																	'b178: {
																		if ((v544 != 0u64)) {
																			{ let b = bits(&v816); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v544.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v827 = i5f8ac43b6fad79d3(cx, fp.wrapping_add(37376), v816[0], v816[1], a0, v422[0], v422[1], v802);
																		v828 = ceq_r(v827, R([vdupq_n_u32(0); 2]));
																		v829 = v828;
																		v830 = bic_r(v816, v829);
																		v831 = any(&v830);
																		if v831 {
																			v833 = i5f8ac43b6fad79d3(cx, fp.wrapping_add(37376), v830[0], v830[1], a0, v428[0], v428[1], v802);
																			v834 = bsl_r(v830, v833, v828);
																			v837 = v834;
																			break 'b184;
																		} else {
																			v837 = v828;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v838 = v837;
																		v839 = bic_r(v816, v838);
																		v840 = any(&v839);
																		if v840 {
																			v842 = ib31bc932a1495a68(cx, fp.wrapping_add(37376), v839[0], v839[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v422[0], v422[1], v802);
																			v844 = bsl_r(v839, ceq_r(v842, R([vdupq_n_u32(0); 2])), v837);
																			v847 = v844;
																			break 'b190;
																		} else {
																			v847 = v837;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v848 = v847;
																		v849 = bic_r(v816, v848);
																		v850 = any(&v849);
																		if v850 {
																			v852 = if7921cfa50fe1244(cx, fp.wrapping_add(37376), v849[0], v849[1], a0, a1[0], a1[1], a2[0], a2[1], v42[0], v42[1], v802, (-1i64 as i32));
																			v854 = bsl_r(v849, ceq_r(v852, R([vdupq_n_u32(0); 2])), v847);
																			v857 = v854;
																			break 'b196;
																		} else {
																			v857 = v847;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v858 = v857;
																		v859 = and_r(v816, v858);
																		v860 = bic_r(v816, v859);
																		v861 = bic_r(v860, v803);
																		v862 = any(&v861);
																		if v862 {
																			v864 = { let c0: R<2> = splat(v802 as u32); i86c478eee8c49f87(cx, fp.wrapping_add(37376), v861[0], v861[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], v456[0], v456[1], a4, a5, v804[0], v804[1]) };
																			v865 = bsl_r(v861, v864, v804);
																			if a3 {
																				v874 = bsl_r(v861, v864, v805);
																				v875 = orr_r(v803, v861);
																				(v868, v869, v870) = (v875, v865, v874);
																				break 'b204;
																			} else {
																				(v868, v869, v870) = (v803, v865, v805);
																				break 'b204;
																			}
																		} else {
																			(v868, v869, v870) = (v803, v804, v805);
																			break 'b204;
																		}
																	}
																	v871 = bic_r(v816, v868);
																	v872 = any(&v871);
																	if v872 {
																		v878 = v802.wrapping_add(1u32);
																		(v801, v802, v803, v804, v805) = (v871, v878, v868, v869, v870);
																		continue 'l162;
																	} else {
																		(v808, v809, v810) = (v868, v869, v870);
																		break 'b170;
																	}
																} else {
																	(v808, v809, v810) = (v803, v804, v805);
																	break 'b170;
																}
															} else {
																(v808, v809, v810) = (v803, v804, v805);
																break 'b170;
															}
														}
														v811 = bic_r(v683, v808);
														v812 = bsl_r(v811, v809, v810);
														v61 = v812;
														break 'b5;
													}
												} else {
													v61 = v682;
													break 'b5;
												}
											}
										} else {
											v61 = v642;
											break 'b5;
										}
									} else {
										v61 = v576;
										break 'b5;
									}
								}
							} else {
								v61 = v475;
								break 'b5;
							}
						} else {
							v61 = v319;
							break 'b5;
						}
					}
				} else {
					v61 = v319;
					break 'b5;
				}
			} else {
				v61 = v86;
				break 'b5;
			}
		} else {
			v61 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v61;
}

/// `clif_bloom_may`, called.
pub(super) unsafe extern "C" fn iac3269e07131c245(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v53: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v17 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v53 = splat(1u32 as u32);
			break 'b3;
		} else {
			v25 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v28 = and_r(v25, splat(v17.wrapping_add(((18446744073709551615u64 as u32))) as u32));
			v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (((v31 as i32)) as u32);
			v34 = a1.wrapping_add(0u32);
			v36 = (v34 & ((18446744073709551608u64 as u32)));
			v38 = v36.wrapping_add(v33.wrapping_mul(8u32));
			v40 = add_r(splat(v38 as u32), R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v43 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v40), 1);
			v44 = { let c0: R<2> = splat(a1 as u32); ic8942f42a3753fd5(cx, fp.wrapping_add(7680), v4[0], v4[1], a0, c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
			v49 = cne_r(and_r(eq64(and_r(v43, v44), v44), splat(1)), splat((0i64 as i32) as u32));
			v50 = bic_r(v4, v49);
			v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

