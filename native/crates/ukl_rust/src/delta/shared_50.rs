//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_given`, called.
pub(super) unsafe extern "C" fn i9e2c57adc40c0e7e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32_o(add64(v29, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
		v34 = id283bf94ed8b0df3(cx, fp.wrapping_add(11776), v4[0], v4[1], v27[0], v27[1], v27[2], v27[3], v33[0], v33[1]);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v37);
			v51 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v58 = lda_u32_o(add64(a2, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v60 = bsl_r(v37, cne_r(v58, v34), v35);
			v63 = v60;
			break 'b3;
		} else {
			v63 = v35;
			break 'b3;
		}
	}
	'b6: {
		v64 = v63;
		v65 = bic_r(v4, v64);
		v66 = any(&v65);
		if v66 {
			v68 = add64(a0, splat64(200u64 as u64));
			v69 = add64(a0, splat64(192u64 as u64));
			v70 = lda_u64(v69, v65);
			v71 = lda_u64(v69, v65);
			v73 = lda_u32_o(add64(v71, splat64(324u64 as u64)), v65);
			v80 = lda_u32_o(add64(v70, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v65);
			v81 = i9d2ed3ada953ed6d(cx, fp.wrapping_add(11776), v65[0], v65[1], v68[0], v68[1], v68[2], v68[3], v80[0], v80[1]);
			v83 = bsl_r(v65, ceq_r(v81, R([vdupq_n_u32(0); 2])), v63);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v63;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v92 = lda_u64(v26, v89);
			v99 = lda_u32_o(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
			v100 = add64(a0, splat64(192u64 as u64));
			v101 = lda_u64(v100, v89);
			v102 = lda_u64(v100, v89);
			v104 = lda_u32_o(add64(v102, splat64(324u64 as u64)), v89);
			v111 = lda_u32_o(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a1), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
			v113 = ceq_r(v99, splat(4294967295u32 as u32));
			v114 = and_r(v89, v113);
			v115 = orr_r(v88, v114);
			v116 = bic_r(v89, v115);
			v117 = any(&v116);
			if v117 {
				(v124, v125, v126, v127) = (v116, 0u32, splat(if false { u32::MAX } else { 0 }), v115);
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v135 = lda_u64(v28, v124);
							v139 = lda_u32(add64(v135, cat_w(add_r(a3, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v124);
							v141 = clt_r(splat(v125 as u32), v139);
							v142 = and_r(v124, v141);
							v143 = any(&v142);
							if v143 {
								'b20: {
									v149 = add_r(a3, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v125))) as u32));
									v150 = lda_u64(v28, v142);
									v153 = lda_u32(add64(v150, cat_w(v149, R([vdupq_n_u32(0); 2]))), v142);
									v154 = ceq_r(v153, splat(3u32 as u32));
									v155 = v154;
									v156 = and_r(v142, v155);
									v157 = any(&v156);
									if v157 {
										v160 = lda_u64(v26, v156);
										v161 = { let c0: R<2> = splat(v125 as u32); id668f076331d7899(cx, fp.wrapping_add(11776), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v160[0], v160[1], v160[2], v160[3], v34[0], v34[1], v99[0], v99[1], v111[0], v111[1], c0[0], c0[1]) };
										v162 = lda_u64(v26, v156);
										v163 = lda_u64(v28, v156);
										v167 = lda_u32(add64(v163, cat_w(add_r(v149, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156);
										v170 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v167.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); id668f076331d7899(cx, fp.wrapping_add(11776), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v162[0], v162[1], v162[2], v162[3], v34[0], v34[1], v99[0], v99[1], v111[0], v111[1], c0[0], c0[1]) };
										v172 = bsl_r(v156, ne64(v161, v170), v154);
										v175 = v172;
										break 'b20;
									} else {
										v175 = v154;
										break 'b20;
									}
								}
								'b25: {
									v176 = v175;
									v177 = and_r(v142, v176);
									v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v126);
									v179 = orr_r(v127, v177);
									v180 = bic_r(v142, v179);
									v181 = any(&v180);
									if v181 {
										'b26: {
											v183 = ceq_r(v153, splat(4u32 as u32));
											v185 = orr_r(v183, ceq_r(v153, splat(5u32 as u32)));
											v186 = v185;
											v187 = and_r(v180, v186);
											v188 = any(&v187);
											if v188 {
												v196 = lda_u64(v26, v187);
												v197 = { let c0: R<2> = splat(v125 as u32); id668f076331d7899(cx, fp.wrapping_add(11776), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], v196[0], v196[1], v196[2], v196[3], v34[0], v34[1], v99[0], v99[1], v111[0], v111[1], c0[0], c0[1]) };
												v198 = lda_u64(v28, v187);
												v202 = lda_u32(add64(v198, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
												v203 = cat_w(v202, R([vdupq_n_u32(0); 2]));
												v207 = lda_u32(add64(v198, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
												v213 = bsl_r(v187, ne64(v197, orr_r(v203, shl64(cat_w(v207, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v185);
												v216 = v213;
												break 'b26;
											} else {
												v216 = v185;
												break 'b26;
											}
										}
										v217 = v216;
										v218 = and_r(v180, v217);
										v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v178);
										v220 = orr_r(v179, v218);
										(v191, v192) = (v220, v219);
										break 'b25;
									} else {
										(v191, v192) = (v179, v178);
										break 'b25;
									}
								}
								v193 = bic_r(v142, v191);
								v194 = any(&v193);
								if v194 {
									v222 = v125.wrapping_add(1u32);
									(v124, v125, v126, v127) = (v193, v222, v192, v191);
									continue 'l12;
								} else {
									(v130, v131) = (v191, v192);
									break 'b17;
								}
							} else {
								(v130, v131) = (v127, v126);
								break 'b17;
							}
						} else {
							(v130, v131) = (v127, v126);
							break 'b17;
						}
					}
					v132 = bic_r(v116, v130);
					v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v131);
					v120 = v133;
					break 'b11;
				}
			} else {
				v120 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v120 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v120;
}

/// `ord_place_pass`, called.
pub(super) unsafe extern "C" fn i9e5b30e04e1cbebc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i4ab408386b11b83e(cx, fp.wrapping_add(6144), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a3, v19, a6, v28, a7[0], a7[1]);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i9e721d3f610e9233(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v341: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v384: bool;
	let mut v443: R<4>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<4>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v173: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v399: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v484: R<4>;
	let mut v485: u64;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v492: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v407: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v518: u64;
	let mut v519: u64;
	let mut v493: R<4>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v212: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v419: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v545: u64;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v231: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v552: u64;
	let mut v553: u64;
	let mut v557: u64;
	let mut v558: u64;
	let mut v621: R<4>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v440: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v632: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v570: bool;
	let mut v635: R<4>;
	let mut v636: u64;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v633: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v255: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v648: u64;
	let mut v649: u64;
	let mut v662: bool;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v683: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v314: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v745: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v618: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v707: R<2>;
	let mut v760: R<4>;
	let mut v761: u64;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v768: u64;
	let mut v769: u64;
	let mut v773: u64;
	let mut v774: u64;
	let mut v783: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v798: bool;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v923: R<2>;
	let mut v924: u32;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v728: R<2>;
	let mut v810: R<4>;
	let mut v811: R<4>;
	let mut v812: u64;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v928: bool;
	let mut v819: u64;
	let mut v820: u64;
	let mut v824: u64;
	let mut v825: u64;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v835: R<2>;
	let mut v836: u32;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: bool;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v840: bool;
	let mut v949: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v861: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v967: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v877: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v1003: u32;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v918: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v40 = id283bf94ed8b0df3(cx, fp.wrapping_add(37376), v3[0], v3[1], v33[0], v33[1], v33[2], v33[3], v39[0], v39[1]);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
						v80 = i135cd9dedcf65d97(cx, fp.wrapping_add(37376), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v40[0], v40[1], v66[0], v66[1], v78[0], v78[1]);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = i1676ee59f066ab98(cx, fp.wrapping_add(37376), v56[0], v56[1], v81[0], v81[1], v81[2], v81[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
						v85 = ceq_r(v80, splat(4294967295u32 as u32));
						v86 = and_r(v56, v85);
						v87 = any(&v86);
						if v87 {
							'b14: {
								v97 = cne_r(v83, splat(4294967295u32 as u32));
								v98 = and_r(v86, v97);
								v99 = bic_r(v86, v97);
								v100 = any(&v98);
								if v100 {
									v108 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); let c2: R<2> = splat(0u32 as u32); i80606079bd242433(cx, fp.wrapping_add(37376), v98[0], v98[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v83[0], v83[1], a3, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c2[0], c2[1]) };
									v111 = v108;
									break 'b14;
								} else {
									v111 = splat(v15 as u32);
									break 'b14;
								}
							}
							v113 = bsl_r(v86, bsl_r(v99, splat(0u32 as u32), v111), splat(0u32 as u32));
							v114 = orr_r(v43, v86);
							(v103, v104) = (v114, v113);
							break 'b11;
						} else {
							(v103, v104) = (v43, splat(0u32 as u32));
							break 'b11;
						}
					}
					v105 = bic_r(v56, v103);
					v106 = any(&v105);
					if v106 {
						v116 = lda_u64(v34, v105);
						v118 = lda_u32_o(add64(v116, v49), v105);
						v121 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
						v130 = ceq_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v121, v130);
						v133 = and_r(v105, v132);
						v134 = bsl_r(v133, splat(0u32 as u32), v104);
						v135 = orr_r(v103, v133);
						v136 = bic_r(v105, v135);
						v137 = any(&v136);
						if v137 {
							'b31: {
								v140 = v121;
								v141 = and_r(v136, v140);
								v142 = bic_r(v136, v140);
								v143 = any(&v141);
								if v143 {
									v146 = v130;
									v147 = bic_r(v141, v146);
									v148 = any(&v147);
									if v148 {
										'b45: {
											v165 = fla((fp as u64).wrapping_add(43264), 80);
											v166 = (l64(a0)[first(&v147) & 7] as u64);
											v168 = eq64(a0, splat64(v166 as u64));
											v169 = bic_r(v147, v168);
											v170 = any(&v169);
											if v170 {
												v173 = (fp as u64).wrapping_add(43264);
												v174 = (fp as u64).wrapping_add(55296);
												i6098d306b71ec322(cx, fp.wrapping_add(46592), v147[0], v147[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v173.wrapping_sub(v174));
												break 'b45;
											} else {
												v178 = (fp as u64).wrapping_add(43264);
												v179 = (fp as u64).wrapping_add(55296);
												i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v147[0], v147[1], v166, v129[0], v129[1], v178.wrapping_sub(v179));
												break 'b45;
											}
										}
										v184 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v185 = bsl_r(v147, v184, splat(0u32 as u32));
										v151 = v185;
										break 'b31;
									} else {
										v151 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v151 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b46: {
								v152 = bsl_r(v142, splat(0u32 as u32), v151);
								v153 = lda_u64(v32, v136);
								v154 = i1676ee59f066ab98(cx, fp.wrapping_add(37376), v136[0], v136[1], v153[0], v153[1], v153[2], v153[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v187 = lda_u64(v67, v162);
									v188 = lda_u64(v67, v162);
									v190 = lda_u32_o(add64(v188, splat64(324u64 as u64)), v162);
									v197 = lda_u32_o(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v162);
									v200 = bsl_r(v162, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v160);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v160;
									break 'b46;
								}
							}
							'b58: {
								v204 = fla((fp as u64).wrapping_add(12544), 368);
								v205 = fla((fp as u64).wrapping_add(24320), 368);
								v206 = (l64(a0)[first(&v136) & 7] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v136, v208);
								v210 = any(&v209);
								if v210 {
									v212 = (fp as u64).wrapping_add(24320);
									v213 = (fp as u64).wrapping_add(72192);
									ibfe5f06e0e2abdc2(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v212.wrapping_sub(v213));
									break 'b58;
								} else {
									v217 = (fp as u64).wrapping_add(24320);
									v218 = (fp as u64).wrapping_add(72192);
									i2ef2c2e643884175(cx, fp.wrapping_add(37376), v136[0], v136[1], v206, a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v217.wrapping_sub(v218));
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							i5869af68183b4f48(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v204[0], v204[1], v204[2], v204[3], v40[0], v40[1], v154[0], v154[1]);
							v224 = ib2fa988c16469591(cx, fp.wrapping_add(37376), v136[0], v136[1], v204[0], v204[1], v204[2], v204[3]);
							(v226, v227, v228, v229, v230) = (v136, v224, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v231 = any(&v226);
									if v231 {
										v240 = cne_r(v227, splat(4294967295u32 as u32));
										v241 = and_r(v226, v240);
										v242 = any(&v241);
										if v242 {
											'b97: {
												v245 = and_r(v241, v140);
												v246 = any(&v245);
												if v246 {
													'b106: {
														v249 = cge_r(v227, v152);
														v250 = v249;
														v251 = bic_r(v245, v250);
														v252 = any(&v251);
														if v252 {
															v262 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v251[0], v251[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v227[0], v227[1]);
															v264 = bsl_r(v251, ceq_r(v262, R([vdupq_n_u32(0); 2])), v249);
															v267 = v264;
															break 'b106;
														} else {
															v267 = v249;
															break 'b106;
														}
													}
													v268 = bsl_r(v245, v267, v121);
													v255 = v268;
													break 'b97;
												} else {
													v255 = v121;
													break 'b97;
												}
											}
											'b117: {
												v256 = v255;
												v257 = and_r(v241, v256);
												v258 = bic_r(v241, v257);
												v259 = bic_r(v258, v228);
												v260 = any(&v259);
												if v260 {
													v270 = i7a9c673bd7846a84(cx, fp.wrapping_add(37376), v259[0], v259[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v227[0], v227[1]);
													v272 = ceq_r(v270, R([vdupq_n_u32(0); 2]));
													v273 = and_r(v259, v272);
													v274 = orr_r(v257, v273);
													v275 = bic_r(v259, v274);
													v276 = bic_r(v275, v228);
													v277 = any(&v276);
													if v277 {
														'b132: {
															v286 = cne_r(v154, splat(4294967295u32 as u32));
															v287 = v286;
															v288 = and_r(v276, v287);
															v289 = any(&v288);
															if v289 {
																v292 = lda_u64(v32, v288);
																v293 = id02fd483925bcb59(cx, fp.wrapping_add(37376), v288[0], v288[1], a0[0], a0[1], a0[2], a0[3], v292[0], v292[1], v292[2], v292[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1], v154[0], v154[1], v80[0], v80[1], v227[0], v227[1], v203[0], v203[1]);
																v295 = bsl_r(v288, ceq_r(v293, R([vdupq_n_u32(0); 2])), v286);
																v298 = v295;
																break 'b132;
															} else {
																v298 = v286;
																break 'b132;
															}
														}
														v299 = v298;
														v300 = and_r(v276, v299);
														v301 = orr_r(v274, v300);
														v302 = bic_r(v276, v301);
														v303 = bic_r(v302, v228);
														v304 = any(&v303);
														if v304 {
															v306 = { let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<4> = splat64(a4 as u64); let c2: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v303[0], v303[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v227[0], v227[1], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v229[0], v229[1]) };
															v307 = bsl_r(v303, v306, v229);
															if a3 {
																v310 = bsl_r(v303, v306, v230);
																v311 = orr_r(v228, v303);
																(v280, v281, v282) = (v311, v307, v310);
																break 'b117;
															} else {
																(v280, v281, v282) = (v228, v307, v230);
																break 'b117;
															}
														} else {
															(v280, v281, v282) = (v228, v229, v230);
															break 'b117;
														}
													} else {
														(v280, v281, v282) = (v228, v229, v230);
														break 'b117;
													}
												} else {
													(v280, v281, v282) = (v228, v229, v230);
													break 'b117;
												}
											}
											v283 = bic_r(v241, v280);
											v284 = any(&v283);
											if v284 {
												v314 = ib2fa988c16469591(cx, fp.wrapping_add(37376), v283[0], v283[1], v204[0], v204[1], v204[2], v204[3]);
												(v226, v227, v228, v229, v230) = (v283, v314, v280, v281, v282);
												continue 'l64;
											} else {
												(v233, v234, v235) = (v280, v281, v282);
												break 'b81;
											}
										} else {
											(v233, v234, v235) = (v228, v229, v230);
											break 'b81;
										}
									} else {
										(v233, v234, v235) = (v228, v229, v230);
										break 'b81;
									}
								}
								v236 = bic_r(v136, v233);
								v237 = any(&v236);
								if v237 {
									'b109: {
										v318 = cne_r(v154, splat(4294967295u32 as u32));
										v319 = and_r(v236, v318);
										v320 = bic_r(v236, v318);
										v321 = any(&v319);
										if v321 {
											v324 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i80606079bd242433(cx, fp.wrapping_add(37376), v319[0], v319[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v154[0], v154[1], a3, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v234[0], v234[1]) };
											v327 = v324;
											break 'b109;
										} else {
											v327 = splat(v15 as u32);
											break 'b109;
										}
									}
									v329 = bsl_r(v236, bsl_r(v320, v234, v327), v235);
									v330 = orr_r(v233, v236);
									(v90, v91, v92) = (v330, v329, v234);
									break 'b8;
								} else {
									(v90, v91, v92) = (v233, v235, v234);
									break 'b8;
								}
							}
						} else {
							(v90, v91, v92) = (v135, v134, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v90, v91, v92) = (v103, v104, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v90, v91, v92) = (v43, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v93 = bic_r(v44, v90);
			v94 = any(&v93);
			if v94 {
				'b23: {
					v332 = lda_u64(v32, v93);
					v333 = add64(a0, splat64(200u64 as u64));
					v334 = iffb9066a4485eb9e(cx, fp.wrapping_add(37376), v93[0], v93[1], v332[0], v332[1], v332[2], v332[3], v333[0], v333[1], v333[2], v333[3], v40[0], v40[1]);
					v336 = cne_r(v334, splat(4294967295u32 as u32));
					v337 = and_r(v93, v336);
					v338 = any(&v337);
					if v338 {
						v341 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v337, 56);
						v343 = fla((fp as u64).wrapping_add(37384), 56);
						v344 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v349 = lda_u32_o(add64(v344, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v334)), R([vdupq_n_u32(0); 2]))), v337);
						v350 = i8e6efcf5b40de46f(cx, fp.wrapping_add(37376), v337[0], v337[1], v333[0], v333[1], v333[2], v333[3], v334[0], v334[1]);
						v352 = cge_r(v349, v350);
						v353 = and_r(v337, v352);
						v354 = bsl_r(v353, splat(0u32 as u32), v91);
						v355 = orr_r(v90, v353);
						v356 = bic_r(v337, v355);
						v357 = any(&v356);
						if v357 {
							v366 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v333), &v356, 56);
							v368 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v369 = fla((fp as u64).wrapping_add(43040), 56);
							v370 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v375 = lda_u32_o(add64(v368, mul64(cat_w(add_r(v370, v334), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v356);
							v376 = iac68457e1027d9d1(cx, fp.wrapping_add(45568), v356[0], v356[1], a0[0], a0[1], a0[2], a0[3], v375[0], v375[1]);
							(v379, v380, v381, v382, v383) = (v356, v349, v355, v92, v354);
							'l26: loop {
								'b42: {
									v384 = any(&v379);
									if v384 {
										v394 = clt_r(v380, v350);
										v395 = and_r(v379, v394);
										v396 = any(&v395);
										if v396 {
											'b54: {
												v399 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v395[0], v395[1], a0[0], a0[1], a0[2], a0[3]);
												v401 = ne64(v399, splat64(0u64 as u64));
												v402 = and_r(v395, v401);
												v403 = any(&v402);
												if v403 {
													{ let mut b = bits(&v402); if b != 0 { let a = l64(add64(v399, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v410 = i46157579c6427d57(cx, fp.wrapping_add(37376), v395[0], v395[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v376[0], v376[1], v376[2], v376[3], v380[0], v380[1]);
												v412 = ceq_r(v410, R([vdupq_n_u32(0); 2]));
												v413 = and_r(v395, v412);
												v414 = bic_r(v395, v413);
												v415 = bic_r(v414, v381);
												v416 = any(&v415);
												if v416 {
													v419 = lda_u64(add64(v376, splat64(600u64 as u64)), v415);
													v425 = lda_u32(add64(v376, add64(v419, cat_w(mul_r(splat(4u32 as u32), v380), R([vdupq_n_u32(0); 2])))), v415);
													v426 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v415[0], v415[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v380[0], v380[1], v425[0], v425[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v382[0], v382[1]) };
													v427 = bsl_r(v415, v426, v382);
													if a3 {
														v436 = bsl_r(v415, v426, v383);
														v437 = orr_r(v381, v415);
														(v430, v431, v432) = (v437, v427, v436);
														break 'b67;
													} else {
														(v430, v431, v432) = (v381, v427, v383);
														break 'b67;
													}
												} else {
													(v430, v431, v432) = (v381, v382, v383);
													break 'b67;
												}
											}
											v433 = bic_r(v395, v430);
											v434 = any(&v433);
											if v434 {
												v440 = add_r(v380, splat(1u32 as u32));
												(v379, v380, v381, v382, v383) = (v433, v440, v430, v431, v432);
												continue 'l26;
											} else {
												(v386, v387, v388) = (v430, v431, v432);
												break 'b42;
											}
										} else {
											(v386, v387, v388) = (v381, v382, v383);
											break 'b42;
										}
									} else {
										(v386, v387, v388) = (v381, v382, v383);
										break 'b42;
									}
								}
								v389 = bic_r(v356, v386);
								v390 = bsl_r(v389, v387, v388);
								v391 = orr_r(v386, v389);
								(v360, v361, v362) = (v391, v390, v387);
								break 'b23;
							}
						} else {
							(v360, v361, v362) = (v355, v354, v92);
							break 'b23;
						}
					} else {
						(v360, v361, v362) = (v90, v91, v92);
						break 'b23;
					}
				}
				v363 = bic_r(v93, v360);
				v364 = any(&v363);
				if v364 {
					v443 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v363, 56);
					v445 = fla((fp as u64).wrapping_add(37416), 56);
					v446 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v447 = cle_r(v446, splat(1u32 as u32));
					v448 = v447;
					v449 = bic_r(v363, v448);
					v450 = fla((fp as u64).wrapping_add(37420), 56);
					v451 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v455 = ceq_r(orr_r(v447, ceq_r(v451, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v456 = and_r(v363, v455);
					v457 = bsl_r(v456, splat(0u32 as u32), v361);
					v458 = orr_r(v360, v456);
					v459 = bic_r(v363, v458);
					v460 = any(&v459);
					if v460 {
						'b51: {
							v463 = lda_u64(v32, v459);
							v464 = mul_r(splat(8u32 as u32), v40);
							v470 = lda_u32_o(add64(v463, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v459);
							v471 = lda_u64(v32, v459);
							v477 = lda_u32_o(add64(v471, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v459);
							v478 = ceq_r(v470, splat(4294967295u32 as u32));
							v479 = v478;
							v480 = bic_r(v459, v479);
							v481 = any(&v480);
							if v481 {
								'b55: {
									v484 = fla((fp as u64).wrapping_add(43264), 80);
									v485 = (l64(a0)[first(&v480) & 7] as u64);
									v487 = eq64(a0, splat64(v485 as u64));
									v488 = bic_r(v480, v487);
									v489 = any(&v488);
									if v489 {
										v513 = (fp as u64).wrapping_add(43264);
										v514 = (fp as u64).wrapping_add(55296);
										i6098d306b71ec322(cx, fp.wrapping_add(46592), v480[0], v480[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], v513.wrapping_sub(v514));
										break 'b55;
									} else {
										v518 = (fp as u64).wrapping_add(43264);
										v519 = (fp as u64).wrapping_add(55296);
										i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v480[0], v480[1], v485, v470[0], v470[1], v518.wrapping_sub(v519));
										break 'b55;
									}
								}
								v524 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v525 = bsl_r(v480, v524, splat(0u32 as u32));
								v492 = v525;
								break 'b51;
							} else {
								v492 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v493 = lda_u64(v34, v459);
							v495 = lda_u32_o(add64(v493, v49), v459);
							v499 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v495.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v500 = bic_r(v459, v499);
							v502 = bsl_r(v500, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v503 = i1b73302785496f87(cx, fp.wrapping_add(37376), v459[0], v459[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
							v504 = v502;
							v505 = ie25edb1e51098161(cx, fp.wrapping_add(37376), v459[0], v459[1], v333[0], v333[1], v333[2], v333[3], v504[0], v504[1], v503[0], v503[1]);
							v506 = sub_r(R([vdupq_n_u32(0); 2]), v504);
							v507 = ie25edb1e51098161(cx, fp.wrapping_add(37376), v459[0], v459[1], v333[0], v333[1], v333[2], v333[3], v506[0], v506[1], v503[0], v503[1]);
							v509 = ceq_r(v477, splat(4294967295u32 as u32));
							v510 = and_r(v459, v509);
							v511 = any(&v510);
							if v511 {
								v529 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 2])));
								v530 = and_r(v510, v529);
								v531 = bsl_r(v530, splat(0u32 as u32), v457);
								v532 = orr_r(v458, v530);
								v533 = bic_r(v510, v532);
								v534 = any(&v533);
								if v534 {
									'b76: {
										v543 = fla((fp as u64).wrapping_add(12800), 368);
										v544 = fla((fp as u64).wrapping_add(24576), 368);
										v545 = (l64(a0)[first(&v533) & 7] as u64);
										v547 = eq64(a0, splat64(v545 as u64));
										v548 = bic_r(v533, v547);
										v549 = any(&v548);
										if v549 {
											v552 = (fp as u64).wrapping_add(24576);
											v553 = (fp as u64).wrapping_add(55296);
											i5530031b11d6037d(cx, fp.wrapping_add(37376), v533[0], v533[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], v552.wrapping_sub(v553));
											break 'b76;
										} else {
											v557 = (fp as u64).wrapping_add(24576);
											v558 = (fp as u64).wrapping_add(55296);
											i36ab32d4124624fa(cx, fp.wrapping_add(37376), v533[0], v533[1], v545, v470[0], v470[1], v557.wrapping_sub(v558));
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v533, 368);
									v563 = ib2fa988c16469591(cx, fp.wrapping_add(37376), v533[0], v533[1], v543[0], v543[1], v543[2], v543[3]);
									(v565, v566, v567, v568, v569) = (v533, v563, v532, v362, v531);
									'l82: loop {
										'b102: {
											v570 = any(&v565);
											if v570 {
												v580 = cne_r(v566, splat(4294967295u32 as u32));
												v581 = and_r(v565, v580);
												v582 = any(&v581);
												if v582 {
													'b118: {
														v585 = i7a9c673bd7846a84(cx, fp.wrapping_add(37376), v581[0], v581[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], v566[0], v566[1]);
														v586 = ceq_r(v585, R([vdupq_n_u32(0); 2]));
														v587 = v586;
														v588 = bic_r(v581, v587);
														v589 = any(&v588);
														if v589 {
															v592 = i88bcfde666ae7d7f(cx, fp.wrapping_add(37376), v588[0], v588[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v566[0], v566[1], (-1i64 as i32));
															v594 = bsl_r(v588, ceq_r(v592, R([vdupq_n_u32(0); 2])), v586);
															v597 = v594;
															break 'b118;
														} else {
															v597 = v586;
															break 'b118;
														}
													}
													'b135: {
														v598 = v597;
														v599 = and_r(v581, v598);
														v600 = bic_r(v581, v599);
														v601 = bic_r(v600, v567);
														v602 = any(&v601);
														if v602 {
															v604 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v601[0], v601[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v566[0], v566[1], v506[0], v506[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v568[0], v568[1]) };
															v605 = bsl_r(v601, v604, v568);
															if a3 {
																v614 = bsl_r(v601, v604, v569);
																v615 = orr_r(v567, v601);
																(v608, v609, v610) = (v615, v605, v614);
																break 'b135;
															} else {
																(v608, v609, v610) = (v567, v605, v569);
																break 'b135;
															}
														} else {
															(v608, v609, v610) = (v567, v568, v569);
															break 'b135;
														}
													}
													v611 = bic_r(v581, v608);
													v612 = any(&v611);
													if v612 {
														v618 = ib2fa988c16469591(cx, fp.wrapping_add(37376), v611[0], v611[1], v543[0], v543[1], v543[2], v543[3]);
														(v565, v566, v567, v568, v569) = (v611, v618, v608, v609, v610);
														continue 'l82;
													} else {
														(v572, v573, v574) = (v608, v609, v610);
														break 'b102;
													}
												} else {
													(v572, v573, v574) = (v567, v568, v569);
													break 'b102;
												}
											} else {
												(v572, v573, v574) = (v567, v568, v569);
												break 'b102;
											}
										}
										v575 = bic_r(v533, v572);
										v576 = bsl_r(v575, v573, v574);
										v577 = orr_r(v572, v575);
										(v537, v538, v539) = (v577, v573, v576);
										break 'b63;
									}
								} else {
									(v537, v538, v539) = (v532, v362, v531);
									break 'b63;
								}
							} else {
								(v537, v538, v539) = (v458, v362, v457);
								break 'b63;
							}
						}
						v540 = bic_r(v459, v537);
						v541 = any(&v540);
						if v541 {
							'b85: {
								v621 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v540[0], v540[1], a0[0], a0[1], a0[2], a0[3]);
								v622 = v505;
								v623 = and_r(v540, v622);
								v624 = bic_r(v540, v622);
								v625 = any(&v623);
								if v625 {
									v628 = bic_r(v623, v509);
									v629 = any(&v628);
									if v629 {
										'b103: {
											v635 = fla((fp as u64).wrapping_add(43264), 80);
											v636 = (l64(a0)[first(&v628) & 7] as u64);
											v638 = eq64(a0, splat64(v636 as u64));
											v639 = bic_r(v628, v638);
											v640 = any(&v639);
											if v640 {
												v643 = (fp as u64).wrapping_add(43264);
												v644 = (fp as u64).wrapping_add(55296);
												i6098d306b71ec322(cx, fp.wrapping_add(46592), v628[0], v628[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], v643.wrapping_sub(v644));
												break 'b103;
											} else {
												v648 = (fp as u64).wrapping_add(43264);
												v649 = (fp as u64).wrapping_add(55296);
												i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v628[0], v628[1], v636, v477[0], v477[1], v648.wrapping_sub(v649));
												break 'b103;
											}
										}
										v654 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v655 = bsl_r(v628, v654, splat(0u32 as u32));
										v632 = v655;
										break 'b85;
									} else {
										v632 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v632 = splat(v15 as u32);
									break 'b85;
								}
							}
							v633 = bsl_r(v624, v492, v632);
							(v657, v658, v659, v660, v661) = (v540, v492, v537, v538, v539);
							'l94: loop {
								'b114: {
									v662 = any(&v657);
									if v662 {
										v671 = clt_r(v658, v633);
										v672 = and_r(v657, v671);
										v673 = any(&v672);
										if v673 {
											'b129: {
												v677 = ne64(v621, splat64(0u64 as u64));
												v678 = and_r(v672, v677);
												v679 = any(&v678);
												if v679 {
													{ let mut b = bits(&v678); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v686 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v672[0], v672[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], v658[0], v658[1]);
												v687 = ceq_r(v686, R([vdupq_n_u32(0); 2]));
												v688 = v687;
												v689 = bic_r(v672, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i7a9c673bd7846a84(cx, fp.wrapping_add(37376), v689[0], v689[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v477[0], v477[1], v658[0], v658[1]);
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 2])), v687);
													v697 = v694;
													break 'b143;
												} else {
													v697 = v687;
													break 'b143;
												}
											}
											'b153: {
												v698 = v697;
												v699 = bic_r(v672, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i88bcfde666ae7d7f(cx, fp.wrapping_add(37376), v699[0], v699[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v658[0], v658[1], (1i64 as i32));
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 2])), v697);
													v707 = v704;
													break 'b153;
												} else {
													v707 = v697;
													break 'b153;
												}
											}
											'b165: {
												v708 = v707;
												v709 = and_r(v672, v708);
												v710 = bic_r(v672, v709);
												v711 = bic_r(v710, v659);
												v712 = any(&v711);
												if v712 {
													v714 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v711[0], v711[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v658[0], v658[1], v504[0], v504[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v660[0], v660[1]) };
													v715 = bsl_r(v711, v714, v660);
													if a3 {
														v724 = bsl_r(v711, v714, v661);
														v725 = orr_r(v659, v711);
														(v718, v719, v720) = (v725, v715, v724);
														break 'b165;
													} else {
														(v718, v719, v720) = (v659, v715, v661);
														break 'b165;
													}
												} else {
													(v718, v719, v720) = (v659, v660, v661);
													break 'b165;
												}
											}
											v721 = bic_r(v672, v718);
											v722 = any(&v721);
											if v722 {
												v728 = add_r(v658, splat(1u32 as u32));
												(v657, v658, v659, v660, v661) = (v721, v728, v718, v719, v720);
												continue 'l94;
											} else {
												(v664, v665, v666) = (v718, v719, v720);
												break 'b114;
											}
										} else {
											(v664, v665, v666) = (v659, v660, v661);
											break 'b114;
										}
									} else {
										(v664, v665, v666) = (v659, v660, v661);
										break 'b114;
									}
								}
								v667 = bic_r(v540, v664);
								v668 = any(&v667);
								if v668 {
									v733 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 2])));
									v734 = and_r(v667, v733);
									v735 = bsl_r(v734, v665, v666);
									v736 = orr_r(v664, v734);
									v737 = bic_r(v667, v736);
									v738 = any(&v737);
									if v738 {
										(v743, v744) = (v737, v477);
										'l138: loop {
											'b152: {
												v745 = any(&v743);
												if v745 {
													v752 = cne_r(v744, splat(4294967295u32 as u32));
													v755 = and_r(v752, cne_r(v744, v470));
													v756 = and_r(v743, v755);
													v757 = any(&v756);
													if v757 {
														'b160: {
															v760 = fla((fp as u64).wrapping_add(13312), 80);
															v761 = (l64(a0)[first(&v756) & 7] as u64);
															v763 = eq64(a0, splat64(v761 as u64));
															v764 = bic_r(v756, v763);
															v765 = any(&v764);
															if v765 {
																v768 = (fp as u64).wrapping_add(13312);
																v769 = (fp as u64).wrapping_add(46080);
																i6098d306b71ec322(cx, fp.wrapping_add(37376), v756[0], v756[1], a0[0], a0[1], a0[2], a0[3], v744[0], v744[1], v768.wrapping_sub(v769));
																break 'b160;
															} else {
																v773 = (fp as u64).wrapping_add(13312);
																v774 = (fp as u64).wrapping_add(46080);
																i0cbfdec812daf0ed(cx, fp.wrapping_add(37376), v756[0], v756[1], v761, v744[0], v744[1], v773.wrapping_sub(v774));
																break 'b160;
															}
														}
														v779 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v780 = bsl_r(v756, v779, v744);
														v781 = bic_r(v756, v736);
														(v743, v744) = (v781, v780);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v748 = ceq_r(v744, v470);
												v749 = and_r(v737, v748);
												v750 = any(&v749);
												if v750 {
													v783 = bsl_r(v749, v477, v744);
													(v792, v793, v794, v795, v796, v797) = (v749, v783, splat(v15 as u32), v736, v665, v735);
													'l161: loop {
														'b174: {
															v798 = any(&v792);
															if v798 {
																v805 = cne_r(v793, v470);
																v806 = and_r(v792, v805);
																v807 = any(&v806);
																if v807 {
																	'b180: {
																		v810 = fla((fp as u64).wrapping_add(13312), 80);
																		v811 = fla((fp as u64).wrapping_add(15872), 80);
																		v812 = (l64(a0)[first(&v806) & 7] as u64);
																		v814 = eq64(a0, splat64(v812 as u64));
																		v815 = bic_r(v806, v814);
																		v816 = any(&v815);
																		if v816 {
																			v819 = (fp as u64).wrapping_add(15872);
																			v820 = (fp as u64).wrapping_add(46080);
																			i6098d306b71ec322(cx, fp.wrapping_add(37376), v806[0], v806[1], a0[0], a0[1], a0[2], a0[3], v793[0], v793[1], v819.wrapping_sub(v820));
																			break 'b180;
																		} else {
																			v824 = (fp as u64).wrapping_add(15872);
																			v825 = (fp as u64).wrapping_add(46080);
																			i0cbfdec812daf0ed(cx, fp.wrapping_add(37376), v806[0], v806[1], v812, v793[0], v793[1], v824.wrapping_sub(v825));
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v806, 80);
																	v831 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v832 = bsl_r(v806, v831, v794);
																	v833 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v806[0], v806[1], v810[0], v810[1], v810[2], v810[3]);
																	(v835, v836, v837, v838, v839) = (v806, 0u32, v795, v796, v797);
																	'l184: loop {
																		'b192: {
																			v840 = any(&v835);
																			if v840 {
																				v849 = clt_r(splat(v836 as u32), v833);
																				v850 = and_r(v835, v849);
																				v851 = any(&v850);
																				if v851 {
																					'b198: {
																						v855 = ne64(v621, splat64(0u64 as u64));
																						v856 = and_r(v850, v855);
																						v857 = any(&v856);
																						if v857 {
																							{ let mut b = bits(&v856); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v864 = { let c0: R<2> = splat(v836 as u32); i68205f221494d9d2(cx, fp.wrapping_add(37376), v850[0], v850[1], a0[0], a0[1], a0[2], a0[3], v810[0], v810[1], v810[2], v810[3], c0[0], c0[1]) };
																						v865 = ceq_r(v864, splat(4294967295u32 as u32));
																						v867 = orr_r(v865, cge_r(v864, v492));
																						v868 = v867;
																						v869 = bic_r(v850, v868);
																						v870 = any(&v869);
																						if v870 {
																							v872 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v869[0], v869[1], a0[0], a0[1], a0[2], a0[3], v832[0], v832[1], v864[0], v864[1]);
																							v874 = bsl_r(v869, ceq_r(v872, R([vdupq_n_u32(0); 2])), v867);
																							v877 = v874;
																							break 'b204;
																						} else {
																							v877 = v867;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v878 = v877;
																						v879 = bic_r(v850, v878);
																						v880 = any(&v879);
																						if v880 {
																							v882 = i7a9c673bd7846a84(cx, fp.wrapping_add(37376), v879[0], v879[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], v864[0], v864[1]);
																							v884 = bsl_r(v879, ceq_r(v882, R([vdupq_n_u32(0); 2])), v877);
																							v887 = v884;
																							break 'b210;
																						} else {
																							v887 = v877;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v888 = v887;
																						v889 = bic_r(v850, v888);
																						v890 = any(&v889);
																						if v890 {
																							v892 = i88bcfde666ae7d7f(cx, fp.wrapping_add(37376), v889[0], v889[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v864[0], v864[1], (-1i64 as i32));
																							v894 = bsl_r(v889, ceq_r(v892, R([vdupq_n_u32(0); 2])), v887);
																							v897 = v894;
																							break 'b218;
																						} else {
																							v897 = v887;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v898 = v897;
																						v899 = and_r(v850, v898);
																						v900 = bic_r(v850, v899);
																						v901 = bic_r(v900, v837);
																						v902 = any(&v901);
																						if v902 {
																							v904 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v901[0], v901[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v864[0], v864[1], v506[0], v506[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v838[0], v838[1]) };
																							v905 = bsl_r(v901, v904, v838);
																							if a3 {
																								v914 = bsl_r(v901, v904, v839);
																								v915 = orr_r(v837, v901);
																								(v908, v909, v910) = (v915, v905, v914);
																								break 'b225;
																							} else {
																								(v908, v909, v910) = (v837, v905, v839);
																								break 'b225;
																							}
																						} else {
																							(v908, v909, v910) = (v837, v838, v839);
																							break 'b225;
																						}
																					}
																					v911 = bic_r(v850, v908);
																					v912 = any(&v911);
																					if v912 {
																						v918 = v836.wrapping_add(1u32);
																						(v835, v836, v837, v838, v839) = (v911, v918, v908, v909, v910);
																						continue 'l184;
																					} else {
																						(v842, v843, v844) = (v908, v909, v910);
																						break 'b192;
																					}
																				} else {
																					(v842, v843, v844) = (v837, v838, v839);
																					break 'b192;
																				}
																			} else {
																				(v842, v843, v844) = (v837, v838, v839);
																				break 'b192;
																			}
																		}
																		v845 = bic_r(v806, v842);
																		v846 = bsl_r(v845, v832, v793);
																		(v792, v793, v794, v795, v796, v797) = (v845, v846, v832, v842, v843, v844);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v800 = bic_r(v749, v795);
														v801 = bsl_r(v800, v796, v797);
														v802 = orr_r(v795, v800);
														(v786, v787, v788) = (v802, v796, v801);
														break 'b162;
													}
												} else {
													(v786, v787, v788) = (v736, v665, v735);
													break 'b162;
												}
											}
											v789 = bic_r(v737, v786);
											v790 = any(&v789);
											if v790 {
												(v923, v924, v925, v926, v927) = (v789, 0u32, v786, v787, v788);
												'l175: loop {
													'b183: {
														v928 = any(&v923);
														if v928 {
															v937 = clt_r(splat(v924 as u32), v492);
															v938 = and_r(v923, v937);
															v939 = any(&v938);
															if v939 {
																'b189: {
																	v943 = ne64(v621, splat64(0u64 as u64));
																	v944 = and_r(v938, v943);
																	v945 = any(&v944);
																	if v945 {
																		{ let mut b = bits(&v944); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v952 = { let c0: R<2> = splat(v924 as u32); i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v938[0], v938[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], c0[0], c0[1]) };
																	v953 = ceq_r(v952, R([vdupq_n_u32(0); 2]));
																	v954 = v953;
																	v955 = bic_r(v938, v954);
																	v956 = any(&v955);
																	if v956 {
																		v958 = { let c0: R<2> = splat(v924 as u32); i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v955[0], v955[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], c0[0], c0[1]) };
																		v959 = bsl_r(v955, v958, v953);
																		v962 = v959;
																		break 'b197;
																	} else {
																		v962 = v953;
																		break 'b197;
																	}
																}
																'b203: {
																	v963 = v962;
																	v964 = bic_r(v938, v963);
																	v965 = any(&v964);
																	if v965 {
																		v967 = { let c0: R<2> = splat(v924 as u32); i7a9c673bd7846a84(cx, fp.wrapping_add(37376), v964[0], v964[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], c0[0], c0[1]) };
																		v969 = bsl_r(v964, ceq_r(v967, R([vdupq_n_u32(0); 2])), v962);
																		v972 = v969;
																		break 'b203;
																	} else {
																		v972 = v962;
																		break 'b203;
																	}
																}
																'b209: {
																	v973 = v972;
																	v974 = bic_r(v938, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = { let c0: R<2> = splat(v924 as u32); i88bcfde666ae7d7f(cx, fp.wrapping_add(37376), v974[0], v974[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], c0[0], c0[1], (-1i64 as i32)) };
																		v979 = bsl_r(v974, ceq_r(v977, R([vdupq_n_u32(0); 2])), v972);
																		v982 = v979;
																		break 'b209;
																	} else {
																		v982 = v972;
																		break 'b209;
																	}
																}
																'b217: {
																	v983 = v982;
																	v984 = and_r(v938, v983);
																	v985 = bic_r(v938, v984);
																	v986 = bic_r(v985, v925);
																	v987 = any(&v986);
																	if v987 {
																		v989 = { let c0: R<2> = splat(v924 as u32); let c1: R<4> = splat64(a4 as u64); let c2: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v986[0], v986[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], v506[0], v506[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v926[0], v926[1]) };
																		v990 = bsl_r(v986, v989, v926);
																		if a3 {
																			v999 = bsl_r(v986, v989, v927);
																			v1000 = orr_r(v925, v986);
																			(v993, v994, v995) = (v1000, v990, v999);
																			break 'b217;
																		} else {
																			(v993, v994, v995) = (v925, v990, v927);
																			break 'b217;
																		}
																	} else {
																		(v993, v994, v995) = (v925, v926, v927);
																		break 'b217;
																	}
																}
																v996 = bic_r(v938, v993);
																v997 = any(&v996);
																if v997 {
																	v1003 = v924.wrapping_add(1u32);
																	(v923, v924, v925, v926, v927) = (v996, v1003, v993, v994, v995);
																	continue 'l175;
																} else {
																	(v930, v931, v932) = (v993, v994, v995);
																	break 'b183;
																}
															} else {
																(v930, v931, v932) = (v925, v926, v927);
																break 'b183;
															}
														} else {
															(v930, v931, v932) = (v925, v926, v927);
															break 'b183;
														}
													}
													v933 = bic_r(v789, v930);
													v934 = bsl_r(v933, v931, v932);
													v60 = v934;
													break 'b5;
												}
											} else {
												v60 = v788;
												break 'b5;
											}
										}
									} else {
										v60 = v735;
										break 'b5;
									}
								} else {
									v60 = v666;
									break 'b5;
								}
							}
						} else {
							v60 = v539;
							break 'b5;
						}
					} else {
						v60 = v457;
						break 'b5;
					}
				} else {
					v60 = v361;
					break 'b5;
				}
			} else {
				v60 = v91;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `wave_seed_open_items`'s chunk of every lane.
pub(super) unsafe fn i9e8b2ac2371c4d5b(cx: Cx) {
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
	i211c3a80a2c2a700(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i9ea6044765027e9b(cx: Cx) {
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
	i60c91d92d89f42c5(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `delta_key_col`, called.
pub(super) unsafe extern "C" fn i9eaada7e1fd6d192(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i9f5028923452c466(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v46[0], v46[1], v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i01cb46412d3f191d(cx, fp.wrapping_add(0), v1[0], v1[1], v10, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe extern "C" fn i9f8ab40eb2cdda08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v8: R<2>;
	let mut v56: i64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v176: R<2>;
	let mut v182: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<4>;
	let mut v234: u32;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v241: R<4>;
	let mut v243: u64;
	let mut v286: R<4>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v274: R<2>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u64;
	let mut v341: u64;
	let mut v342: u32;
	let mut v343: u32;
	let mut v344: u64;
	let mut v345: u64;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	v8 = k;
	v56 = 0i64;
	v60 = (fp as u64).wrapping_add(7936);
	v61 = (fp as u64).wrapping_add(49152);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(32256), v8[0], v8[1], v60.wrapping_sub(v61));
	v64 = fla((fp as u64).wrapping_add(7936), 176);
	v65 = (l64(v64)[first(&v8) & 7] as u64);
	core::ptr::copy((v65 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v67 = i0521637286ba8265(cx, fp.wrapping_add(32256), v8[0], v8[1], a3[0], a3[1], a3[2], a3[3], a27);
	v69 = ceq_r(v67, splat(4294967295u32 as u32));
	v70 = and_r(v8, v69);
	v71 = bic_r(v8, v70);
	v72 = any(&v71);
	if v72 {
		v74 = (words2(v67)[first(&v71) & 7] as u32);
		v75 = ib2c8daa93f6f3f3d(cx, fp.wrapping_add(32256), v71[0], v71[1], a3[0], a3[1], a3[2], a3[3], v74);
		v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v71);
		v78 = mul_r(v67, v77);
		v81 = add64(splat64(a1 as u64), mul64(cat_w(v78, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v83 = lda_u32(add64(a3, splat64(16u64 as u64)), v71);
		v84 = mul_r(v67, v83);
		v86 = add64(splat64(a2 as u64), cat_w(v84, R([vdupq_n_u32(0); 2])));
		v90 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v92 = mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v93 = add64(splat64(a4 as u64), v92);
		v94 = add64(splat64(a5 as u64), v92);
		v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v71, v90), 4);
		v97 = cne_r(v96, splat(0u32 as u32));
		v98 = v97;
		v99 = bic_r(v71, v98);
		v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v90), 4);
		v104 = orr_r(v97, cne_r(v101, splat(0u32 as u32)));
		v105 = and_r(v71, v104);
		v106 = orr_r(v70, v105);
		v107 = bic_r(v71, v106);
		v108 = any(&v107);
		if v108 {
			v113 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(8u32 as u32)), a28);
			v114 = lda_u32(a3, v107);
			v119 = lda_u32_o(add64(v93, mul64(cat_w(add_r(splat(0u32 as u32), v114), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v107);
			v121 = cge_r(v113, v119);
			v122 = and_r(v107, v121);
			v123 = orr_r(v106, v122);
			v124 = bic_r(v107, v123);
			v125 = any(&v124);
			if v125 {
				v129 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v124, v78), 4);
				v130 = if29bf7ac1a461212(cx, fp.wrapping_add(32256), v124[0], v124[1], v60, v129[0], v129[1]);
				v132 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v124, v78), 4);
				v133 = if29bf7ac1a461212(cx, fp.wrapping_add(32256), v124[0], v124[1], v60, v132[0], v132[1]);
				v135 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v124, v84), 1);
				v137 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v124, v84), 1);
				v138 = (words2(v135)[first(&v124) & 7] as u32);
				v139 = (words2(v137)[first(&v124) & 7] as u32);
				v140 = iad601837352cad1e(cx, fp.wrapping_add(32256), v124[0], v124[1], v130[0], v130[1], v130[2], v130[3], v133[0], v133[1], v133[2], v133[3], v113[0], v113[1], v138, v139);
				v141 = mul_r(splat(8u32 as u32), v113);
				v147 = lda_u32_o(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v124);
				v148 = ceq_r(v140, splat(4294967295u32 as u32));
				v151 = orr_r(v148, ceq_r(v147, splat(268435455u32 as u32)));
				v152 = and_r(v124, v151);
				v153 = orr_r(v123, v152);
				v154 = bic_r(v124, v153);
				v155 = any(&v154);
				if v155 {
					v162 = add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
					v163 = lda_u32(v162, v154);
					v169 = lda_u32_o(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v154);
					v170 = mul_r(splat(8u32 as u32), v169);
					v176 = lda_u32_o(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v154);
					v182 = lda_u32_o(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v154);
					v188 = lda_u32_o(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v154);
					v189 = cne_r(v163, splat(6u32 as u32));
					v190 = ceq_r(v163, splat(6u32 as u32));
					v191 = ceq_r(v163, splat(7u32 as u32));
					v192 = orr_r(v190, v191);
					v193 = v191;
					v194 = and_r(v154, v193);
					v195 = bic_r(v154, v193);
					v201 = lda_u32_o(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v194);
					v202 = bsl_r(v195, v147, v201);
					v204 = ceq_r(v202, splat(268435455u32 as u32));
					v205 = and_r(v154, v204);
					v206 = orr_r(v153, v205);
					v207 = bic_r(v154, v206);
					v208 = any(&v207);
					if v208 {
						v215 = lda_u32_o(add64(v81, mul64(cat_w(add_r(splat(2u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v207);
						v216 = if29bf7ac1a461212(cx, fp.wrapping_add(32256), v207[0], v207[1], v60, v215[0], v215[1]);
						(v219, v220) = (v207, 0u32);
						'l11: loop {
							'b16: {
								v221 = any(&v219);
								if v221 {
									v228 = clt_r(splat(v220 as u32), v188);
									v229 = and_r(v219, v228);
									v230 = any(&v229);
									if v230 {
										'b21: {
											v233 = i7fdd1240a907cb59(cx, fp.wrapping_add(32256), v229[0], v229[1], v60, v176[0], v176[1], v182[0], v182[1], v220);
											v234 = v220.wrapping_add(1u32);
											v236 = clt_r(splat(v234 as u32), v188);
											v237 = and_r(v229, v236);
											v238 = any(&v237);
											if v238 {
												v241 = fla((fp as u64).wrapping_add(23808), 128);
												v243 = ((v220 as u64)).wrapping_mul(8u64);
												stj_u64(v237, v233, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v243 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b21;
											} else {
												break 'b21;
											}
										}
										'b27: {
											v248 = v189;
											v249 = and_r(v229, v248);
											v250 = any(&v249);
											if v250 {
												{ let c0: R<2> = splat(v220 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(32256), v249[0], v249[1], v216[0], v216[1], v216[2], v216[3], v147[0], v147[1], c0[0], c0[1], v233[0], v233[1], v233[2], v233[3]) };
												break 'b27;
											} else {
												break 'b27;
											}
										}
										'b35: {
											v255 = v192;
											v256 = and_r(v229, v255);
											v257 = any(&v256);
											if v257 {
												'b38: {
													v260 = ceq_r(splat(v234 as u32), v188);
													v261 = and_r(v256, v260);
													v262 = bic_r(v256, v260);
													v263 = any(&v261);
													if v263 {
														v274 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v261);
														v276 = cat_w(sub_r(splat(4294967295u32 as u32), v274), R([vdupq_n_u32(0); 2]));
														v279 = v276;
														break 'b38;
													} else {
														v279 = splat64(v56 as u64);
														break 'b38;
													}
												}
												{ let c0: R<2> = splat(v220 as u32); let c1: R<4> = bsl_w(v262, v233, v279); i728e0eb191f338b1(cx, fp.wrapping_add(32256), v256[0], v256[1], v216[0], v216[1], v216[2], v216[3], v202[0], v202[1], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3]) };
												break 'b35;
											} else {
												break 'b35;
											}
										}
										v266 = bic_r(v229, v206);
										v267 = any(&v266);
										if v267 {
											(v219, v220) = (v266, v234);
											continue 'l11;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							}
							'b22: {
								v223 = v189;
								v224 = and_r(v207, v223);
								v225 = any(&v224);
								if v225 {
									v286 = lda_u64(add64(v216, splat64(600u64 as u64)), v224);
									sta_u32_o(add64(v216, add64(v286, cat_w(mul_r(splat(4u32 as u32), v147), R([vdupq_n_u32(0); 2])))), v224, splat((-1i64 as i32) as u32));
									{ let c0: R<2> = splat((-1i64 as i32) as u32); i547a68874960ae16(cx, fp.wrapping_add(33792), v224[0], v224[1], v216[0], v216[1], v216[2], v216[3], v147[0], v147[1], c0[0], c0[1]) };
									break 'b22;
								} else {
									break 'b22;
								}
							}
							'b28: {
								v296 = v192;
								v297 = and_r(v207, v296);
								v298 = any(&v297);
								if v298 {
									v301 = lda_u64(add64(v216, splat64(600u64 as u64)), v297);
									sta_u32_o(add64(v216, add64(v301, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2])))), v297, splat((1i64 as i32) as u32));
									{ let c0: R<2> = splat((1i64 as i32) as u32); i547a68874960ae16(cx, fp.wrapping_add(33792), v297[0], v297[1], v216[0], v216[1], v216[2], v216[3], v202[0], v202[1], c0[0], c0[1]) };
									break 'b28;
								} else {
									break 'b28;
								}
							}
							v312 = cne_r(v137, splat(4u32 as u32));
							v313 = and_r(v207, v312);
							v314 = orr_r(v206, v313);
							v315 = bic_r(v207, v314);
							v316 = any(&v315);
							if v316 {
								'b41: {
									v318 = add64(v81, splat64(40u64 as u64));
									v319 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v315, v78), 4);
									v320 = if29bf7ac1a461212(cx, fp.wrapping_add(32256), v315[0], v315[1], v60, v319[0], v319[1]);
									v321 = (l64(v133)[first(&v315) & 7] as u64);
									v323 = eq64(v133, splat64(v321 as u64));
									v324 = bic_r(v315, v323);
									v325 = (l64(v320)[first(&v315) & 7] as u64);
									v327 = eq64(v320, splat64(v325 as u64));
									v328 = bic_r(v315, v327);
									v329 = orr_r(v324, v328);
									v330 = any(&v329);
									if v330 {
										v333 = (l64(v81)[first(&v315) & 7] as u64);
										v334 = (words2(v135)[first(&v315) & 7] as u32);
										v335 = (words2(v137)[first(&v315) & 7] as u32);
										v336 = (fp as u64).wrapping_add(27904);
										v337 = (fp as u64).wrapping_add(35840);
										{ let c0: R<4> = splat64(0u64 as u64); if7633963d58f51d3(cx, fp.wrapping_add(32256), v315[0], v315[1], v333, v133[0], v133[1], v133[2], v133[3], v320[0], v320[1], v320[2], v320[3], 2u32, v334, v335, c0[0], c0[1], c0[2], c0[3], v336.wrapping_sub(v337)) };
										break 'b41;
									} else {
										v341 = (l64(v81)[first(&v315) & 7] as u64);
										v342 = (words2(v135)[first(&v315) & 7] as u32);
										v343 = (words2(v137)[first(&v315) & 7] as u32);
										v344 = (fp as u64).wrapping_add(27904);
										v345 = (fp as u64).wrapping_add(35840);
										i03e130c56ffe4eeb(cx, fp.wrapping_add(32256), v315[0], v315[1], v341, v321, v325, 2u32, v342, v343, 0u64, v344.wrapping_sub(v345));
										break 'b41;
									}
								}
								v349 = fla((fp as u64).wrapping_add(27904), 56);
								v350 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v315, v78), 4);
								v351 = if29bf7ac1a461212(cx, fp.wrapping_add(32256), v315[0], v315[1], v60, v350[0], v350[1]);
								v352 = fla((fp as u64).wrapping_add(23808), 128);
								v353 = sub_r(v188, splat(1u32 as u32));
								v354 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v140.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
								{ let c0: R<4> = splat64(v60 as u64); let c1: R<2> = splat(if true { u32::MAX } else { 0 }); let c2: R<2> = orr_r(v354, add_r(v202, splat(1u32 as u32))); if1c701a2803371f2(cx, fp.wrapping_add(32256), v315[0], v315[1], c0[0], c0[1], c0[2], c0[3], v130[0], v130[1], v130[2], v130[3], v349[0], v349[1], v349[2], v349[3], v351[0], v351[1], v351[2], v351[3], v140[0], v140[1], v352[0], v352[1], v352[2], v352[3], v353[0], v353[1], c1[0], c1[1], c2[0], c2[1]) };
								v358 = bic_r(v315, v296);
								sta_u32(v162, v315, bsl_r(v358, splat(3u32 as u32), splat(4u32 as u32)));
								v361 = and_r(v315, v296);
								v362 = any(&v361);
								if v362 {
									v364 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v361, v78), 4);
									v365 = if29bf7ac1a461212(cx, fp.wrapping_add(32256), v361[0], v361[1], v60, v364[0], v364[1]);
									v367 = lda_u32_o(add64(v133, splat64(360u64 as u64)), v361);
									i7d94e14a43a7d4a2(cx, fp.wrapping_add(32256), v361[0], v361[1], v365[0], v365[1], v365[2], v365[3], v367[0], v367[1], v140[0], v140[1], v216[0], v216[1], v216[2], v216[3], v202[0], v202[1]);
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
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_val`, called.
pub(super) unsafe extern "C" fn i9fc08d3ae2399894(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i11b6b77036e0126f(cx, fp.wrapping_add(2048), v18[0], v18[1], a0, a1, a2[0], a2[1], a2[2], a2[3], a3, a4[0], a4[1], v25[0], v25[1]);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `po_admitted`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i9fea292159da116d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v20: i32;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v131: bool;
	let mut v150: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	'b3: {
		v4 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v4);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			v28 = ic3399e88337b2963(cx, fp.wrapping_add(35840), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 2])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v4, v34);
		v36 = bic_r(v4, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = iabd3f427dc8e6f60(cx, fp.wrapping_add(45568), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
				v42 = { let c0: R<2> = splat(5u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(45568), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v40[0], v40[1], v41[0], v41[1], c0[0], c0[1]) };
				v43 = lda_u64(a1, v36);
				v45 = lda_u32_o(add64(v43, splat64(408u64 as u64)), v36);
				v46 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v47 = lda_u64(a1, v36);
				v49 = lda_u32_o(add64(v47, splat64(412u64 as u64)), v36);
				v50 = cat_w(v49, R([vdupq_n_u32(0); 2]));
				v51 = fla((fp as u64).wrapping_add(10240), 368);
				v52 = lda_u32(v21, v36);
				v54 = lda_u64(add64(a1, splat64(24u64 as u64)), v36);
				v56 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v57 = fla((fp as u64).wrapping_add(22016), 368);
				v58 = (l64(a0)[first(&v36) & 7] as u64);
				v60 = eq64(a0, splat64(v58 as u64));
				v61 = bic_r(v36, v60);
				v62 = any(&v61);
				if v62 {
					v67 = (words2(v52)[first(&v36) & 7] as u32);
					v68 = (fp as u64).wrapping_add(22016);
					v69 = (fp as u64).wrapping_add(66560);
					i98fcb3840992d750(cx, fp.wrapping_add(35840), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v67, 0u32, v54[0], v54[1], v54[2], v54[3], 1u32, v56[0], v56[1], v56[2], v56[3], v68.wrapping_sub(v69));
					break 'b9;
				} else {
					v73 = (words2(v52)[first(&v36) & 7] as u32);
					v74 = (fp as u64).wrapping_add(22016);
					v75 = (fp as u64).wrapping_add(66560);
					ife57c07d947a6150(cx, fp.wrapping_add(35840), v36[0], v36[1], v58, v73, 0u32, v54[0], v54[1], v54[2], v54[3], 1u32, v56[0], v56[1], v56[2], v56[3], v74.wrapping_sub(v75));
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22016), &v36, 368);
			v80 = ib2fa988c16469591(cx, fp.wrapping_add(35840), v36[0], v36[1], v51[0], v51[1], v51[2], v51[3]);
			(v82, v83, v84, v85) = (v36, v80, v35, splat(if true { u32::MAX } else { 0 }));
			'l10: loop {
				'b15: {
					v86 = any(&v82);
					if v86 {
						v94 = cne_r(v83, splat(4294967295u32 as u32));
						v95 = and_r(v82, v94);
						v96 = any(&v95);
						if v96 {
							'b20: {
								v99 = lda_u32(v21, v95);
								v100 = { let c0: R<2> = splat(2u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(35840), v95[0], v95[1], a0[0], a0[1], a0[2], a0[3], v99[0], v99[1], v83[0], v83[1], c0[0], c0[1]) };
								v102 = ne64(v100, v42);
								v103 = and_r(v95, v102);
								v104 = bic_r(v95, v103);
								v105 = bic_r(v104, v84);
								v106 = any(&v105);
								if v106 {
									'b21: {
										v109 = lda_u32(v21, v105);
										v110 = { let c0: R<2> = splat(3u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(35840), v105[0], v105[1], a0[0], a0[1], a0[2], a0[3], v109[0], v109[1], v83[0], v83[1], c0[0], c0[1]) };
										v111 = lda_u32(v21, v105);
										v112 = { let c0: R<2> = splat(4u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(35840), v105[0], v105[1], a0[0], a0[1], a0[2], a0[3], v111[0], v111[1], v83[0], v83[1], c0[0], c0[1]) };
										v113 = eq64(v110, v46);
										v114 = eq64(v110, v50);
										v115 = v114;
										v116 = and_r(v105, v115);
										v117 = bic_r(v105, v115);
										v118 = any(&v116);
										if v118 {
											v126 = i1498d97bc3b2645b(cx, fp.wrapping_add(35840), v116[0], v116[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v112[0], v112[1], v112[2], v112[3], a3[0], a3[1], a3[2], a3[3]);
											v127 = and_r(v126, splat(1));
											v130 = v127;
											break 'b21;
										} else {
											v130 = splat(v20 as u32);
											break 'b21;
										}
									}
									'b26: {
										v131 = any(&v117);
										if v131 {
											v133 = ia14f89eb2656d4dc(cx, fp.wrapping_add(35840), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], true, v113[0], v113[1], v112[0], v112[1], v112[2], v112[3]);
											v135 = bsl_r(v117, and_r(v133, splat(1)), v130);
											v138 = v135;
											break 'b26;
										} else {
											v138 = v130;
											break 'b26;
										}
									}
									v139 = cne_r(v138, R([vdupq_n_u32(0); 2]));
									v140 = ia14f89eb2656d4dc(cx, fp.wrapping_add(35840), v105[0], v105[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], false, v113[0], v113[1], v112[0], v112[1], v112[2], v112[3]);
									v142 = orr_r(v140, and_r(v114, v139));
									v145 = and_r(ceq_r(v139, R([vdupq_n_u32(0); 2])), v142);
									v146 = and_r(v105, v145);
									v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v85);
									v148 = orr_r(v84, v146);
									(v121, v122) = (v148, v147);
									break 'b20;
								} else {
									(v121, v122) = (v84, v85);
									break 'b20;
								}
							}
							v123 = bic_r(v95, v121);
							v124 = any(&v123);
							if v124 {
								v150 = ib2fa988c16469591(cx, fp.wrapping_add(35840), v123[0], v123[1], v51[0], v51[1], v51[2], v51[3]);
								(v82, v83, v84, v85) = (v123, v150, v121, v122);
								continue 'l10;
							} else {
								(v88, v89) = (v121, v122);
								break 'b15;
							}
						} else {
							(v88, v89) = (v84, v85);
							break 'b15;
						}
					} else {
						(v88, v89) = (v84, v85);
						break 'b15;
					}
				}
				v90 = bic_r(v36, v88);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), v89);
				v65 = v91;
				break 'b8;
			}
		} else {
			v65 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v65;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn ia0078430b1838a38(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn ia00d42e7bb155a22(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = ia6fe039ff9eeefd2(cx, fp.wrapping_add(0), v2[0], v2[1], v9, a1[0], a1[1]);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

