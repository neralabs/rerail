//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_given`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36eda3352222ea5c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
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
	let mut v55: R<2>;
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
		v34 = i8096fd2ab1584026(cx, fp.wrapping_add(11776), v4, v27, v33);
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
			v55 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(0u32 as u32))));
			v58 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v37, v55), 1);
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
			v81 = i6a4d59365a296a3e(cx, fp.wrapping_add(11776), v65, v68, v80);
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
										v161 = i390032407727d0a5(cx, fp.wrapping_add(11776), v156, a0, v160, v34, v99, v111, splat(v125 as u32));
										v162 = lda_u64(v26, v156);
										v163 = lda_u64(v28, v156);
										v167 = lda_u32(add64(v163, cat_w(add_r(v149, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156);
										v170 = i390032407727d0a5(cx, fp.wrapping_add(11776), v156, a0, v162, v34, v99, v111, and_r(R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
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
												v197 = i390032407727d0a5(cx, fp.wrapping_add(11776), v187, a0, v196, v34, v99, v111, splat(v125 as u32));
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

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36f43b04ad01b757(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v21: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<2>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v145: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v167: bool;
	let mut v146: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<4>;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v189: u32;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u64;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: u64;
	let mut v248: u32;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v276: u64;
	let mut v278: u32;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v321: u64;
	let mut v323: u32;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v371: R<4>;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v381: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v382: u32;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	v21 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	id2cda19a67145539(cx, fp.wrapping_add(34816), v21);
	v83 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v83 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = ic2c17aa8155b9af3(cx, fp.wrapping_add(34816), v21, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = ib9bd12cf59c960a7(cx, fp.wrapping_add(34816), v21, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v107 = ceq_r(a30, splat(0u32 as u32));
			v108 = v107;
			v109 = and_r(v21, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words2(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v150 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v151 = if4efe24dd03617c6(cx, fp.wrapping_add(34816), v21, v80, v150);
			v152 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v80 as u64) as *const u8, (v152 as u64) as *mut u8, 176);
			v154 = (((v97 as u64)) as *const u64).read_unaligned();
			v156 = if4efe24dd03617c6(cx, fp.wrapping_add(41472), v21, v152, ((v154 as u32)));
			v158 = (((v94.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v159 = if4efe24dd03617c6(cx, fp.wrapping_add(34816), v21, v80, v158);
			v161 = (((v156.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v167 = i65f176a58fd6c97a(cx, fp.wrapping_add(34816), v21, v105, 2u32, ((436u32.wrapping_add(4u32.wrapping_mul((((v161 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v167)) {
				return ;
			} else {
				'b18: {
					v171 = (v106 == 0u32);
					if v171 {
						v175 = v107;
						break 'b18;
					} else {
						v175 = splat(if v171 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b21: {
					v176 = v175;
					v177 = and_r(v21, v176);
					v178 = any(&v177);
					if v178 {
						v180 = fla((fp as u64).wrapping_add(22016), 16);
						v182 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v183 = if4efe24dd03617c6(cx, fp.wrapping_add(34816), v177, v80, v182);
						v184 = fla((fp as u64).wrapping_add(35072), 16);
						zrob((fp as u64).wrapping_add(35072), &v177, 16);
						stj_u64(v177, splat64(v183 as u64), |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
						v187 = fla((fp as u64).wrapping_add(35080), 16);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						stj_u32(v177, splat(v189 as u32), |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
						v191 = fla((fp as u64).wrapping_add(35840), 16);
						cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(35072), &v177, 16);
						v193 = fla((fp as u64).wrapping_add(22528), 16);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35072), &v177, 16);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(35072), &v177, 16);
						v196 = v151.wrapping_add(388u64);
						v197 = fla((fp as u64).wrapping_add(34816), 16);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35072), &v177, 16);
						v199 = fla((fp as u64).wrapping_add(35840), 24);
						v200 = v159.wrapping_add(332u64);
						v201 = (((v200 as u64)) as *const u32).read_unaligned();
						v203 = v201.wrapping_sub(31u32).wrapping_add(27u32);
						v204 = (fp as u64).wrapping_add(36608);
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v203);
						v206 = (fp as u64).wrapping_add(40960);
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v209 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v210 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v209);
						v212 = ceq_r(v210, splat(4294967295u32 as u32));
						v213 = bic_r(v177, v212);
						(((v196 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v213, v210, splat(0u32 as u32)))[last(&v177)] as u32));
						v216 = v151.wrapping_add(392u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v218 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v218.wrapping_sub(31u32).wrapping_add(28u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v224 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v225 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v224);
						v227 = ceq_r(v225, splat(4294967295u32 as u32));
						v228 = bic_r(v177, v227);
						(((v216 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v228, v225, splat(0u32 as u32)))[last(&v177)] as u32));
						v231 = v151.wrapping_add(396u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v233 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v233.wrapping_sub(31u32).wrapping_add(29u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v239 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v240 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v239);
						v242 = ceq_r(v240, splat(4294967295u32 as u32));
						v243 = bic_r(v177, v242);
						(((v231 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v243, v240, splat(0u32 as u32)))[last(&v177)] as u32));
						v246 = v151.wrapping_add(400u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v248 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v248.wrapping_sub(31u32).wrapping_add(21u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v254 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v255 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v254);
						v257 = ceq_r(v255, splat(4294967295u32 as u32));
						v258 = bic_r(v177, v257);
						(((v246 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v258, v255, splat(0u32 as u32)))[last(&v177)] as u32));
						v261 = v151.wrapping_add(404u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v263 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v263.wrapping_sub(31u32).wrapping_add(22u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v269 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v270 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v269);
						v272 = ceq_r(v270, splat(4294967295u32 as u32));
						v273 = bic_r(v177, v272);
						(((v261 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v273, v270, splat(0u32 as u32)))[last(&v177)] as u32));
						v276 = v151.wrapping_add(408u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v278 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v278.wrapping_sub(31u32).wrapping_add(23u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v284 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v285 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v284);
						v287 = ceq_r(v285, splat(4294967295u32 as u32));
						v288 = bic_r(v177, v287);
						(((v276 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v288, v285, splat(0u32 as u32)))[last(&v177)] as u32));
						v291 = v151.wrapping_add(412u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v293 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v293.wrapping_sub(31u32).wrapping_add(30u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v299 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v300 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v299);
						v302 = ceq_r(v300, splat(4294967295u32 as u32));
						v303 = bic_r(v177, v302);
						(((v291 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v303, v300, splat(0u32 as u32)))[last(&v177)] as u32));
						v306 = v151.wrapping_add(416u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v308 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v308.wrapping_sub(31u32).wrapping_add(7u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v314 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v315 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v314);
						v317 = ceq_r(v315, splat(4294967295u32 as u32));
						v318 = bic_r(v177, v317);
						(((v306 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v318, v315, splat(0u32 as u32)))[last(&v177)] as u32));
						v321 = v151.wrapping_add(420u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v323 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v323.wrapping_sub(31u32).wrapping_add(24u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v329 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v330 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v329);
						v332 = ceq_r(v330, splat(4294967295u32 as u32));
						v333 = bic_r(v177, v332);
						(((v321 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v333, v330, splat(0u32 as u32)))[last(&v177)] as u32));
						v336 = v151.wrapping_add(424u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v338 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v338.wrapping_sub(31u32).wrapping_add(25u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v344 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v345 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v344);
						v347 = ceq_r(v345, splat(4294967295u32 as u32));
						v348 = bic_r(v177, v347);
						(((v336 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v348, v345, splat(0u32 as u32)))[last(&v177)] as u32));
						v351 = v151.wrapping_add(428u64);
						cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(22016), &v177, 16);
						v353 = (((v200 as u64)) as *const u32).read_unaligned();
						i9820ed3a624cbed6(cx, fp.wrapping_add(38400), v177, v159, v353.wrapping_sub(31u32).wrapping_add(26u32));
						core::ptr::copy((v206 as u64) as *const u8, (v204 as u64) as *mut u8, 24);
						cpy(at((fp as u64).wrapping_add(35840), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						v359 = i49bca82fa9c1e41b(cx, fp.wrapping_add(38400), v177, v199);
						v360 = i56b0991e43ac4776(cx, fp.wrapping_add(38400), v177, v197, v199, v359);
						v362 = ceq_r(v360, splat(4294967295u32 as u32));
						v363 = bic_r(v177, v362);
						(((v351 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v363, v360, splat(0u32 as u32)))[last(&v177)] as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v368 = fla((fp as u64).wrapping_add(22016), 176);
				v369 = fla((fp as u64).wrapping_add(27648), 4);
				i963c2132cf277533(cx, fp.wrapping_add(34816), v21, v80, v156, v159, v106);
				v371 = fla((fp as u64).wrapping_add(47104), 176);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(47104), &v21, 176);
				v374 = i5e3d2e655c609172(cx, fp.wrapping_add(34816), v21, v80, v156, v106);
				(v376, v377, v378) = (v21, a30, splat(0u32 as u32));
				'l22: loop {
					'b27: {
						v379 = any(&v376);
						if v379 {
							v385 = clt_r(v377, splat(v374 as u32));
							v386 = and_r(v376, v385);
							v387 = any(&v386);
							if v387 {
								'b32: {
									v390 = cne_r(v377, splat(0u32 as u32));
									v391 = v390;
									v392 = and_r(v386, v391);
									v393 = any(&v392);
									if v393 {
										v396 = add64(v368, splat64(8u64 as u64));
										v397 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v398 = add64(v368, splat64(40u64 as u64));
										v399 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v400 = i917ba6de7b58708c(cx, fp.wrapping_add(35840), v392, v397, v398, v399, v377);
										v402 = bsl_r(v392, ceq_r(v400, splat(0u32 as u32)), v390);
										v405 = v402;
										break 'b32;
									} else {
										v405 = v390;
										break 'b32;
									}
								}
								'b35: {
									v406 = v405;
									v407 = and_r(v386, v406);
									v408 = any(&v407);
									if v408 {
										v410 = ia7f7a1c296235b9f(cx, fp.wrapping_add(35840), v407, v368, v377);
										v411 = bsl_r(v407, v410, v405);
										v414 = v411;
										break 'b35;
									} else {
										v414 = v405;
										break 'b35;
									}
								}
								v415 = v414;
								v416 = bic_r(v386, v415);
								v419 = bsl_r(v386, add_r(v378, bsl_r(v416, splat(0u32 as u32), splat(1u32 as u32))), v378);
								if v387 {
									v421 = add_r(v377, splat(a31 as u32));
									(v376, v377, v378) = (v386, v421, v419);
									continue 'l22;
								} else {
									v381 = v419;
									break 'b27;
								}
							} else {
								v381 = v378;
								break 'b27;
							}
						} else {
							v381 = v378;
							break 'b27;
						}
					}
					v382 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(34816), v21, v381, a30, a31, a27);
					if v110 {
						(((v151.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v106)) as u64))) as u64)) as *mut u32).write_unaligned(v382);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3735c28cb81502f3(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i1c061d5031337090(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3778900c04f4c6f8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = if0755a05b8d2ce1e(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `po_estimate`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37a2839cabad95cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v39: R<4>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v160: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v161: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v152: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v163: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v164: R<4>;
	let mut v113: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v202: u32;
	let mut v141: bool;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	'b3: {
		v3 = k;
		v205 = fla((fp as u64).wrapping_add(0), 4);
		v206 = (fp as u64).wrapping_add(0);
		v207 = a6.wrapping_sub(v206);
		v208 = add64(v205, splat64(v207 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = iceb5577eced03565(cx, fp.wrapping_add(14336), v3, a0, a1, a2);
		{ let v = splat(3u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(14336), v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, 0u32, splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(splat(v42 as u32), v22);
						v57 = and_r(v54, splat(if ((v42 < 16u32)) { u32::MAX } else { 0 }));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((v42 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla((fp as u64).wrapping_add(11776), 8);
										v73 = i6a0fa4f437e2d158(cx, fp.wrapping_add(14336), v68, a0, a1, a2, v42, v72);
										v74 = fla((fp as u64).wrapping_add(13056), 24);
										i62892efa2be6d24e(cx, fp.wrapping_add(14336), v68, a0, a3, v42, v74);
										v76 = ceq_r(v73, splat(4u32 as u32));
										v78 = orr_r(v76, ceq_r(v73, splat(5u32 as u32)));
										v79 = v78;
										v80 = and_r(v68, v79);
										v81 = any(&v80);
										if v81 {
											v92 = ld64n((fp as u64).wrapping_add(11776) as u64);
											v93 = fla((fp as u64).wrapping_add(12288), 8);
											v94 = i0c873a07e4f1613c(cx, fp.wrapping_add(14336), v80, a0, a3, v42, v92, v93);
											v95 = bsl_r(v80, v94, v78);
											v98 = v95;
											break 'b21;
										} else {
											v98 = v78;
											break 'b21;
										}
									}
									'b31: {
										v99 = v98;
										v100 = and_r(v68, v99);
										v101 = bic_r(v68, v99);
										v102 = any(&v100);
										if v102 {
											v104 = fla((fp as u64).wrapping_add(12288), 8);
											v105 = ld64n((fp as u64).wrapping_add(12288) as u64);
											v106 = ia535c5f3056ad31d(cx, fp.wrapping_add(14336), v100, v105, splat64(65536u64 as u64));
											v107 = bsl_w(v100, v106, v43);
											v108 = bsl_r(v100, splat(1u32 as u32), v44);
											(v111, v112) = (v107, v108);
											break 'b31;
										} else {
											(v111, v112) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v113 = any(&v101);
										if v113 {
											'b42: {
												v115 = ld_u64(((fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v117 = eq64(v115, splat64(0u64 as u64));
												v118 = and_r(v101, v117);
												v119 = bic_r(v101, v117);
												v120 = any(&v118);
												if v120 {
													v134 = ia7cd0f33a5fc0408(cx, fp.wrapping_add(14336), v118, a5, 65536u64);
													v135 = bsl_w(v118, v134, v111);
													v136 = bsl_r(v118, splat(4u32 as u32), v112);
													(v139, v140) = (v135, v136);
													break 'b42;
												} else {
													(v139, v140) = (v111, v112);
													break 'b42;
												}
											}
											v141 = any(&v119);
											if v141 {
												v143 = fla((fp as u64).wrapping_add(13072), 24);
												v144 = ld_u64(((fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
												v145 = ia535c5f3056ad31d(cx, fp.wrapping_add(14336), v119, v144, splat64(65536u64 as u64));
												v146 = ld_u64(((fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v148 = bsl_w(v119, bsl_w(v119, { let w0 = l64(v145); let w1 = l64(v146); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v139);
												v149 = bsl_r(v119, splat(2u32 as u32), v140);
												(v123, v124) = (v148, v149);
												break 'b39;
											} else {
												(v123, v124) = (v139, v140);
												break 'b39;
											}
										} else {
											(v123, v124) = (v111, v112);
											break 'b39;
										}
									}
									v125 = ceq_r(v45, splat(4294967295u32 as u32));
									v128 = orr_r(v125, lt64(v123, v46));
									v129 = and_r(v68, v128);
									v130 = bsl_w(v129, v123, v46);
									v131 = bsl_r(v129, v124, v47);
									v132 = bsl_r(v129, splat(v42 as u32), v45);
									(v84, v85, v86, v87, v88) = (v123, v124, v132, v130, v131);
									break 'b19;
								} else {
									(v84, v85, v86, v87, v88) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v89 = bic_r(v58, v32);
							v90 = any(&v89);
							if v90 {
								v152 = v42.wrapping_add(1u32);
								(v41, v42, v43, v44, v45, v46, v47) = (v89, v152, v84, v85, v86, v87, v88);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v87, v88, v86);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					{ let v = v51; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v34, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					(v158, v159, v160) = (v34, 0u32, v50);
					'l20: loop {
						'b30: {
							v161 = any(&v158);
							if v161 {
								v166 = clt_r(splat(v159 as u32), v22);
								v169 = and_r(v166, splat(if ((v159 < 16u32)) { u32::MAX } else { 0 }));
								v170 = and_r(v158, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v176 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((v159 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v179 = orr_r(v176, ceq_r(splat(v159 as u32), v52));
										v180 = and_r(v170, v179);
										v181 = bic_r(v170, v180);
										v182 = bic_r(v181, v32);
										v183 = any(&v182);
										if v183 {
											v186 = fla((fp as u64).wrapping_add(11776), 24);
											i62892efa2be6d24e(cx, fp.wrapping_add(14336), v182, a0, a3, v159, v186);
											v188 = fla((fp as u64).wrapping_add(11784), 24);
											v189 = ld_u64(((fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
											v191 = lt64(splat64(1u64 as u64), v189);
											v192 = bic_r(v182, v191);
											v193 = bsl_w(v192, splat64(1u64 as u64), v189);
											v195 = bsl_w(v182, bsl_w(v182, { let w0 = l64(v160); let w1 = l64(v193); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v160);
											v198 = v195;
											break 'b36;
										} else {
											v198 = v160;
											break 'b36;
										}
									}
									v199 = bic_r(v170, v32);
									v200 = any(&v199);
									if v200 {
										v202 = v159.wrapping_add(1u32);
										(v158, v159, v160) = (v199, v202, v198);
										continue 'l20;
									} else {
										v163 = v198;
										break 'b30;
									}
								} else {
									v163 = v160;
									break 'b30;
								}
							} else {
								v163 = v160;
								break 'b30;
							}
						}
						v164 = bsl_w(v34, v163, v33);
						v39 = v164;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37ad89ebcf9379fb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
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
		id1fcb8c70fb8b08e(cx, fp.wrapping_add(62464), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = if4efe24dd03617c6(cx, fp.wrapping_add(62464), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(62464), v2, v26, v22);
		v29 = (fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = if4efe24dd03617c6(cx, fp.wrapping_add(62464), v2, a0, v32);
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
				ifb929bde3b3be0aa(cx, fp.wrapping_add(62464), v2, v13);
				v48 = (fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(62464), v2, v13);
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
				ifb929bde3b3be0aa(cx, fp.wrapping_add(62464), v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (fp as u64).wrapping_add(46336);
				ib4ebceebdc0148dc(cx, fp.wrapping_add(62464), v2, v13, v33);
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
			v86 = iec0140816193778f(cx, fp.wrapping_add(62464), v2, v20);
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

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37c4dd085ff81221(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i3cfe27887cfd7385(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i006468d3a3d6b212(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `perm_span`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37c8ee8d38cfc95f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v19: i64;
	let mut v23: i64;
	let mut v27: i64;
	let mut v32: u64;
	'b5: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i002029c08ae51bb1(cx, fp.wrapping_add(2048), v2, v7, a1);
		v10 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v10 as u64) as *mut u8, 0, 8);
		(((v10 as u64)) as *mut u32).write_unaligned(0u32);
		v13 = (fp as u64).wrapping_add(1284);
		(((v13 as u64)) as *mut u32).write_unaligned(0u32);
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v9 < v16)) {
			v19 = i178f3d10b8974fa4(cx, fp.wrapping_add(2048), v2, v7, v9);
			if ((v19 == a1)) {
				v23 = i178f3d10b8974fa4(cx, fp.wrapping_add(2048), v2, v8, v9);
				(((v10 as u64)) as *mut u32).write_unaligned(((v23 as u32)));
				v27 = i178f3d10b8974fa4(cx, fp.wrapping_add(2048), v2, v8, v9.wrapping_add(1u32));
				(((v13 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v32 = (fp as u64).wrapping_add(1536);
	core::ptr::copy((v10 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
	return ;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i383097cdeb9fa137(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i67a9edfe35788fce(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = if6d45b8e9b9dd367(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `cache_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i386b050c858a261e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v61: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = ib55ddacc3948c449(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v6, v13);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v39, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = ie7e55bebe01a7070(cx, fp.wrapping_add(2560), v1, a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v39, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v39, v40);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v61 = (v38.wrapping_add(1u32) & v33);
					if v55 {
						(v38, v39, v40) = (v61, v52, v53);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3892e2bbe232076f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_crows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i389c325135d3dbec(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `rr_counted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i38ebed64d0bb0979(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = i16be3bd6569fe594(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i16be3bd6569fe594(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i390032407727d0a5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v52: R<4>;
	let mut v54: u64;
	let mut v101: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v102: u64;
	let mut v68: R<4>;
	let mut v103: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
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
				v31 = i283bae82ac185916(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = idd9f8fe4a68cb271(cx, fp.wrapping_add(9216), v34, a0, a3, a4, v31);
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
							v57 = idd9f8fe4a68cb271(cx, fp.wrapping_add(9216), v46, a0, a3, a4, splat(11u32.wrapping_add(v51) as u32));
							{ let v: R<4> = v57; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v46, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v46, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v101 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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
				v66 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v46);
				v67 = fla((fp as u64).wrapping_add(7168), 4);
				v102 = (fp as u64).wrapping_add(7168);
				v68 = fla((fp as u64).wrapping_add(8192), 4);
				v103 = (fp as u64).wrapping_add(8192);
				v69 = id7dfd9b41b940ab8(cx, fp.wrapping_add(9216), v46, a0, v66, v102, v103);
				v71 = ceq_r(v69, R([vdupq_n_u32(0); 2]));
				v72 = and_r(v46, v71);
				v73 = bsl_w(v72, splat64((0i64 as i64) as u64), v45);
				v74 = orr_r(v44, v72);
				v75 = bic_r(v46, v74);
				v76 = any(&v75);
				if v76 {
					v88 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r))));
					v89 = i68faf86f9c46b729(cx, fp.wrapping_add(9216), v75, a0, v88);
					v90 = fla((fp as u64).wrapping_add(8320), 4);
					v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r))));
					v95 = lda_u32_o(add64(v89, cat_w(add_r(v91, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
					v97 = bsl_w(v75, cat_w(v95, R([vdupq_n_u32(0); 2])), v73);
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
			v37 = i744cfab7ef399831(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3909fc464188d704(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i1e37f55be9eac450(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3947158d85b16947(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i0ec7ffd0865bcc17(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = ia5ee5be4c39949ac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i398776623e1c70af(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v12 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = lda_u32_o(add64(a0, cat_w(v13, R([vdupq_n_u32(0); 2]))), v1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = ic43a1e0bc1a89bde(cx, fp.wrapping_add(3072), v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `semi_change_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i398cfeaf7b84d518(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ic0b9df4dafe4b2a0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i39966120c55d48b7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = ieb17f86f3b8f7ff3(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = ic5b32944b06324c2(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i39c58b6abb9529be(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	iadb3c7cbc85aab0e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i39d23a4e696ecf82(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a295387713bd6bd(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v36: R<2>;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v136: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u64;
	let mut v159: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	v36 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(7936);
	v82 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v36);
	v84 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v84 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v88 = (((v82.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v89 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v36, a27);
	if ((v89 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v93 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v36, v89);
			v97 = a1.wrapping_add((((v89.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v100 = a2.wrapping_add(((v89.wrapping_mul(v79) as u64)));
			v106 = ((v89.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = a4.wrapping_add(v106);
			v108 = a5.wrapping_add(v106);
			v110 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v111 = (v110 != 0u32);
			if v111 {
				v118 = v111;
				break 'b5;
			} else {
				v115 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v116 = (v115 != 0u32);
				v118 = v116;
				break 'b5;
			}
		}
		if v118 {
			return ;
		} else {
			v123 = add_r(splat(a27.wrapping_sub(v93).wrapping_mul(8u32) as u32), a28);
			v128 = (((v107.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v36, v130);
			v132 = bic_r(v36, v131);
			v133 = any(&v132);
			if v133 {
				'b12: {
					v135 = v100.wrapping_add(56u64);
					v136 = (((v135 as u64)) as *const u32).read_unaligned();
					if ((((v136.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v142 = v97.wrapping_add(8u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v143);
						v146 = (((v100.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v148 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, ((v146 as u32)));
						i98a7ebda611b083b(cx, fp.wrapping_add(20480), v132, v144, v148);
						v150 = (((v142 as u64)) as *const u32).read_unaligned();
						v151 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v150);
						v152 = (((v142 as u64)) as *const u32).read_unaligned();
						v153 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v132, v88, v152);
						v155 = (((v153.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v132, v151, v155);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v159 = (((v135 as u64)) as *const u32).read_unaligned();
				if ((((v159.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v164 = v97.wrapping_add(16u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v165);
					(((v166.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
					v169 = (((v164 as u64)) as *const u32).read_unaligned();
					v170 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v169);
					(((v170.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v164 as u64)) as *const u32).read_unaligned();
					v174 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v173);
					(((v174.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v164 as u64)) as *const u32).read_unaligned();
					v178 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v177);
					(((v178.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v164 as u64)) as *const u32).read_unaligned();
					v182 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v181);
					(((v182.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v164 as u64)) as *const u32).read_unaligned();
					v186 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v185);
					(((v186.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v189 = (((v164 as u64)) as *const u32).read_unaligned();
					v190 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v189);
					(((v190.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v193 = (((v164 as u64)) as *const u32).read_unaligned();
					v194 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v193);
					(((v194.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v164 as u64)) as *const u32).read_unaligned();
					v198 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v197);
					(((v198.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v164 as u64)) as *const u32).read_unaligned();
					v202 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v201);
					(((v202.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v205 = (((v164 as u64)) as *const u32).read_unaligned();
					v206 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v205);
					(((v206.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v209 = (((v164 as u64)) as *const u32).read_unaligned();
					v210 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v209);
					(((v210.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v213);
					(((v214.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
					v217 = (((v164 as u64)) as *const u32).read_unaligned();
					v218 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v217);
					(((v218.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v164 as u64)) as *const u32).read_unaligned();
					v222 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v221);
					(((v222.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v164 as u64)) as *const u32).read_unaligned();
					v226 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v225);
					(((v226.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v164 as u64)) as *const u32).read_unaligned();
					v230 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v229);
					(((v230.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v233);
					(((v234.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v164 as u64)) as *const u32).read_unaligned();
					v238 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v237);
					(((v238.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v164 as u64)) as *const u32).read_unaligned();
					v242 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v241);
					(((v242.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v164 as u64)) as *const u32).read_unaligned();
					v246 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v245);
					(((v246.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v164 as u64)) as *const u32).read_unaligned();
					v250 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v249);
					(((v250.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v164 as u64)) as *const u32).read_unaligned();
					v254 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v253);
					(((v254.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v164 as u64)) as *const u32).read_unaligned();
					v258 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v257);
					(((v258.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v164 as u64)) as *const u32).read_unaligned();
					v262 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v261);
					(((v262.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v164 as u64)) as *const u32).read_unaligned();
					v266 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v265);
					(((v266.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v164 as u64)) as *const u32).read_unaligned();
					v270 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v269);
					(((v270.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v164 as u64)) as *const u32).read_unaligned();
					v274 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v273);
					(((v274.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v164 as u64)) as *const u32).read_unaligned();
					v278 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v277);
					(((v278.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v164 as u64)) as *const u32).read_unaligned();
					v282 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v281);
					(((v282.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v285 = (((v164 as u64)) as *const u32).read_unaligned();
					v286 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v285);
					(((v286.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v289 = (((v164 as u64)) as *const u32).read_unaligned();
					v290 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v289);
					(((v290.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v293 = (((v164 as u64)) as *const u32).read_unaligned();
					v294 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v132, v81, v293);
					v295 = (((v164 as u64)) as *const u32).read_unaligned();
					v296 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v132, v88, v295);
					v298 = (((v296.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v132, v294, v298);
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

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a3867e6b42d854b(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i9a6e9355ae75704a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a4eb356458822f5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) {
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(a2 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `cache_index_room`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a5cae6aac8159c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

