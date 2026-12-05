//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `extra_col`, called.
pub(super) unsafe fn ia8355f60b049fa3d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v70: R<2>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(v24, v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = add_r(splat(64u32 as u32), mul_r(v24, splat(16u32 as u32)));
							v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, cat_w(add_r(v45, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v65, v70, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = i46cdd481f457e64d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `probe_of_key`, called.
pub(super) unsafe fn ia8590d7c0a1e172c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v16: R<4>;
	let mut v35: R<4>;
	let mut v40: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v44: R<2>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v30 = clt_r(v12, a4);
				v31 = and_r(v11, v30);
				v32 = any(&v31);
				if v32 {
					v35 = cat_w(v12, R([vdupq_n_u32(0); 2]));
					v40 = bsl_w(v31, orr_r(v13, shlv64(v35, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
					if v32 {
						v44 = bsl_r(v31, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v31, v44, v40);
						continue 'l1;
					} else {
						v16 = v40;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((cx.fp as u64).wrapping_add(6912), 368);
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = (l64(a2)[first(&v1) & 7] as u64);
			v24 = eq64(a2, splat64(v22 as u64));
			v25 = bic_r(v1, v24);
			v26 = orr_r(v21, v25);
			v27 = any(&v26);
			if v27 {
				i572ace6d6107c5c5(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v16, a4);
				v48 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				break 'b11;
			} else {
				i52c837c5edf015d2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, v18, a1, v22, a3, v16, a4);
				v52 = fla((cx.fp as u64).wrapping_add(61440), 368);
				cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
				break 'b11;
			}
		}
		v55 = fla((cx.fp as u64).wrapping_add(18944), 368);
		cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
		return ;
	}
}

/// `wv_flips`, called.
pub(super) unsafe fn ia89222530b29c419(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v31 = lda_u32(add64(v27, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v36 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v37 = and_r(v1, v36);
			v38 = bic_r(v1, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v45 = add64(a0, splat64(184u64 as u64));
					v46 = lda_u64(v45, v38);
					v47 = (a4 > (0i64 as i32));
					if v47 {
						v52 = 3u32;
						break 'b8;
					} else {
						v52 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v53 = mul_r(splat(8u32 as u32), a2);
					v59 = lda_u32(add64(v46, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v52 as u32)))), R([vdupq_n_u32(0); 2]))), v38);
					v60 = lda_u64(v45, v38);
					if v47 {
						v64 = 2u32;
						break 'b11;
					} else {
						v64 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v70 = lda_u32(add64(v60, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v64 as u32)))), R([vdupq_n_u32(0); 2]))), v38);
					v71 = i70a7f4d3d3a38aac(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, a1, a2, v59, a3, v70);
					v72 = ceq_r(v71, splat(4294967295u32 as u32));
					v73 = v72;
					v74 = and_r(v38, v73);
					v75 = any(&v74);
					if v75 {
						v77 = i70a7f4d3d3a38aac(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v74, a0, a1, a2, v59, a3, v59);
						v79 = bsl_r(v74, ceq_r(v77, a3), v72);
						v82 = v79;
						break 'b14;
					} else {
						v82 = v72;
						break 'b14;
					}
				}
				v83 = bsl_r(v38, v82, splat(if true { u32::MAX } else { 0 }));
				v43 = v83;
				break 'b5;
			} else {
				v43 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v41 = i5439d549d0021f01(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1, a2, a3, a4);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `k0_pass_docs_inner`, called.
pub(super) unsafe fn ia8f73bf1a5f92e06(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v10: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v115: R<2>;
	let mut v112: u32;
	let mut v113: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v128: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v129: R<2>;
	let mut v157: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<4>;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: u32;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v191: u32;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v266: bool;
	let mut v223: R<4>;
	let mut v225: u32;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: u32;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v268: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v269: u32;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v260: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	v10 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(8704);
	v64 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v10, a5, a3, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v10, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = a29.wrapping_sub(v73);
			v90 = ceq_r(a30, splat(0u32 as u32));
			v91 = v90;
			v92 = and_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v95 = a27.wrapping_add(0u64);
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v101 = (v89 >= v100);
					if v101 {
						v115 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v112 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v113 = (v112 != 0u32);
							if v113 {
								v128 = splat(if v113 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v124 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v126 = bsl_r(v92, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
								v128 = v126;
								break 'b13;
							}
						}
						v129 = bsl_r(v92, v128, splat(if v101 { u32::MAX } else { 0 }));
						v115 = v129;
						break 'b8;
					}
				}
				v116 = v115;
				v117 = bic_r(v92, v116);
				v119 = (words2(bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)))[first(&v92) & 7] as u32);
				(((v95 as u64)) as *mut u32).write_unaligned(v119);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v106 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (v106 != 0u32);
		if v107 {
			return ;
		} else {
			v133 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v10, v63, v133);
			v135 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v63 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
			v137 = (((v80 as u64)) as *const u64).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v10, v135, ((v137 as u32)));
			v141 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v10, v63, v141);
			v144 = (((v139.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v150 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v10, v88, 2u32, splat64(((420u32.wrapping_add(4u32.wrapping_mul((((v144 as u32)).wrapping_add(1u32)))) as u64)) as u64));
			v152 = ceq_r(v150, R([vdupq_n_u32(0); 2]));
			v153 = and_r(v10, v152);
			v154 = bic_r(v10, v153);
			v155 = any(&v154);
			if v155 {
				'b18: {
					v157 = (v89 == 0u32);
					if v157 {
						v162 = v90;
						break 'b18;
					} else {
						v162 = splat(if v157 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b22: {
					v163 = v162;
					v164 = and_r(v154, v163);
					v165 = any(&v164);
					if v165 {
						v167 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v169 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v164, v63, v169);
						v171 = fla((cx.fp as u64).wrapping_add(35072), 16);
						zrob((cx.fp as u64).wrapping_add(35072), &v164, 16);
						{ let i = words2(iota(0)); stj_u64(v164, splat64(v170 as u64), |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v174 = fla((cx.fp as u64).wrapping_add(35080), 16);
						v176 = (((v170.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v164, splat(v176 as u32), |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v178 = fla((cx.fp as u64).wrapping_add(35840), 16);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(35072), &v164, 16);
						v180 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35840), &v164, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v164, 16);
						(v193, v194) = (v164, splat(0u32 as u32));
						'l21: loop {
							'b28: {
								v195 = any(&v193);
								if v195 {
									v218 = clt_r(v194, splat(7u32 as u32));
									v219 = and_r(v193, v218);
									v220 = any(&v219);
									if v220 {
										'b36: {
											v223 = fla((cx.fp as u64).wrapping_add(23296), 24);
											v225 = (((v142.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
											v227 = add_r(splat(v225.wrapping_sub(7u32) as u32), v194);
											v228 = fla((cx.fp as u64).wrapping_add(24064), 24);
											i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v219, v142, v227);
											v230 = fla((cx.fp as u64).wrapping_add(37376), 24);
											cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(37376), &v219, 24);
											cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v219, 24);
											v233 = i683517c7bdd782f8(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v219, v223);
											v234 = i6794eca82e809689(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v219, v167, v223, v233);
											v236 = ceq_r(v194, splat(6u32 as u32));
											v237 = bic_r(v219, v236);
											v238 = any(&v237);
											if v238 {
												v241 = add_r(v194, splat(3u32 as u32));
												v243 = bsl_r(v237, ({ let w0 = words2(v241); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) }), splat(6u32 as u32));
												v246 = v243;
												break 'b36;
											} else {
												v246 = splat(6u32 as u32);
												break 'b36;
											}
										}
										v248 = add_r(splat(388u32 as u32), mul_r(splat(4u32 as u32), v246));
										v250 = add64(splat64(v134 as u64), cat_w(v248, R([vdupq_n_u32(0); 2])));
										v252 = ceq_r(v234, splat(4294967295u32 as u32));
										v253 = bic_r(v219, v252);
										{ let i = words2(v248); stj_u32(v219, bsl_r(v253, v234, splat(0u32 as u32)), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v256 = bic_r(v219, v153);
										v257 = any(&v256);
										if v257 {
											v260 = bsl_r(v256, add_r(v194, splat(1u32 as u32)), v194);
											(v193, v194) = (v256, v260);
											continue 'l21;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
							v197 = bic_r(v164, v153);
							v198 = fla((cx.fp as u64).wrapping_add(23040), 24);
							v200 = (((base_on(&v197, (v142.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
							v202 = v200.wrapping_sub(28u32).wrapping_add(7u32);
							v203 = fla((cx.fp as u64).wrapping_add(23808), 24);
							i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v197, v142, splat(v202 as u32));
							v205 = fla((cx.fp as u64).wrapping_add(37376), 24);
							cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(37376), &v197, 24);
							cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(23808), &v197, 24);
							v208 = i683517c7bdd782f8(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v197, v198);
							v209 = i6794eca82e809689(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v197, v167, v198, v208);
							v210 = v134.wrapping_add(416u64);
							v212 = ceq_r(v209, splat(4294967295u32 as u32));
							v213 = bic_r(v197, v212);
							if any(&v197) { (((v210 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v213, v209, splat(0u32 as u32)))[last(&v197)] as u32)); }
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v185 = fla((cx.fp as u64).wrapping_add(22016), 176);
				v186 = fla((cx.fp as u64).wrapping_add(27648), 176);
				ibae59aa6edfbcdd7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v154, v63, v139, v142, v89);
				v188 = fla((cx.fp as u64).wrapping_add(47104), 176);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(47104), &v154, 176);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27648), &v154, 176);
				v191 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v154, v63, v139, v89);
				(v263, v264, v265) = (v154, a30, splat(0u32 as u32));
				'l25: loop {
					'b35: {
						v266 = any(&v263);
						if v266 {
							v274 = clt_r(v264, splat(v191 as u32));
							v275 = and_r(v263, v274);
							v276 = any(&v275);
							if v276 {
								'b43: {
									v279 = cne_r(v264, splat(0u32 as u32));
									v280 = v279;
									v281 = and_r(v275, v280);
									v282 = any(&v281);
									if v282 {
										v285 = add64(v185, splat64(8u64 as u64));
										v286 = ld_u64(((cx.fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v287 = add64(v185, splat64(40u64 as u64));
										v288 = ld_u64(((cx.fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v289 = i3446394ac60eb88b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v281, v286, v287, v288, v264);
										v291 = bsl_r(v281, ceq_r(v289, splat(0u32 as u32)), v279);
										v294 = v291;
										break 'b43;
									} else {
										v294 = v279;
										break 'b43;
									}
								}
								'b46: {
									v295 = v294;
									v296 = and_r(v275, v295);
									v297 = any(&v296);
									if v297 {
										v299 = ib52a55dbf4c327fe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v296, v185, v264);
										v300 = bsl_r(v296, v299, v294);
										v303 = v300;
										break 'b46;
									} else {
										v303 = v294;
										break 'b46;
									}
								}
								v304 = v303;
								v305 = bic_r(v275, v304);
								v308 = bsl_r(v275, add_r(v265, bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32))), v265);
								v309 = bic_r(v275, v153);
								v310 = any(&v309);
								if v310 {
									v313 = bsl_r(v309, add_r(v264, splat(a31 as u32)), v264);
									(v263, v264, v265) = (v309, v313, v308);
									continue 'l25;
								} else {
									v268 = v308;
									break 'b35;
								}
							} else {
								v268 = v265;
								break 'b35;
							}
						} else {
							v268 = v265;
							break 'b35;
						}
					}
					v269 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v154, v268, a30, a31, a27);
					v270 = and_r(v154, v91);
					v271 = any(&v270);
					if v271 {
						(((v134.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v89)) as u64))) as u64)) as *mut u32).write_unaligned(v269);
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

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe fn ia9917a057190341f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `packed_get`, called.
pub(super) unsafe fn ia9b1251095aabac0(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i764572866529c852(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, splat(a1 as u32));
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, splat(0u32 as u32));
			v29 = i764572866529c852(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, splat(a1 as u32));
			v31 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), splat(a1 as u32));
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), splat(a1 as u32));
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn ia9baab9a11c13eb3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `probe_may`, called.
pub(super) unsafe fn ia9f6f4cef8dd5b28(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v112: R<2>;
	let mut v115: i64;
	let mut v116: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v127: R<4>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v148: u32;
	let mut v144: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v164: R<2>;
	let mut v138: R<4>;
	let mut v139: u32;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, splat(0u32 as u32), v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = add_r(splat(64u32 as u32), mul_r(v29, splat(16u32 as u32)));
					v50 = lda_u32(add64(v24, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v41);
					v55 = lda_u64(add64(v23, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v29)), R([vdupq_n_u32(0); 2]))), v41);
					v58 = lda_u32(add64(v24, cat_w(v46, R([vdupq_n_u32(0); 2]))), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, splat(0u32 as u32), v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(v72, v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, cat_w(add_r(add_r(v46, splat(8u32 as u32)), v72), R([vdupq_n_u32(0); 2]))), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<2, 4>(shrv64(splat64(v99 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v72), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v112 = bsl_r(v107, add_r(v72, splat(1u32 as u32)), v72);
										(v71, v72, v73) = (v107, v112, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v115 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v116 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v116 > 1u32)) {
										'b27: {
											if v83 {
												v148 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v148)) {
													(v138, v139) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v140 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v139);
														v142 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v138, ((v140 as u64)));
														if v83 {
															v154 = v139.wrapping_add(1u32);
															if v83 {
																v157 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v154 < v157)) {
																	(v138, v139) = (v142, v154);
																	continue 'l28;
																} else {
																	v144 = v142;
																	break 'b27;
																}
															} else {
																v144 = v142;
																break 'b27;
															}
														} else {
															v144 = v142;
															break 'b27;
														}
													}
												} else {
													v144 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v144 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v145 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v144, 24301u64);
										v146 = v145;
										v127 = v146;
										break 'b22;
									} else {
										v127 = splat64(v115 as u64);
										break 'b22;
									}
								}
								v128 = lo::<2, 4>(v55);
								v130 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v127);
								v131 = i49f235436e51a34f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v128, v130);
								v133 = ceq_r(v131, splat(0u32 as u32));
								v134 = and_r(v82, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v31);
								v136 = orr_r(v30, v134);
								(v120, v121) = (v136, v135);
								break 'b19;
							} else {
								(v120, v121) = (v30, v31);
								break 'b19;
							}
						}
						v122 = bic_r(v41, v120);
						v123 = any(&v122);
						if v123 {
							v164 = bsl_r(v122, add_r(v29, splat(1u32 as u32)), v29);
							(v28, v29, v30, v31) = (v122, v164, v120, v121);
							continue 'l1;
						} else {
							(v34, v35) = (v120, v121);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `fx_rounds_own`, called.
pub(super) unsafe fn iaa0b81d7e871c17c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = id30f4e7ee48f685f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wave_map_scan`'s chunk of every lane.
pub(super) unsafe fn iaac210a50ed62725(cx: Cx) {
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
	i83e32f0ecc52d097(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_dict_limit`, called.
pub(super) unsafe fn iabd8c604bbff4745(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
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
	let mut v47: bool;
	let mut v44: bool;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v65: u32;
	let mut v60: u64;
	let mut v72: u32;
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
							v47 = any(&v4);
							if v47 {
								'b21: {
									v51 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
									v53 = v51.checked_div(((v15 as u64))).unwrap_or(0);
									v54 = 1u64.wrapping_shl(v29 as u32);
									if ((v54 < v53)) {
										v60 = v54;
										break 'b21;
									} else {
										v60 = v53;
										break 'b21;
									}
								}
								if ((v60 > v27)) {
									v43 = v60;
									break 'b12;
								} else {
									v43 = v27;
									break 'b12;
								}
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v65 = v26.wrapping_add(1u32);
						if v44 {
							'b26: {
								if v22 {
									v72 = v15;
									break 'b26;
								} else {
									v72 = 32u32;
									break 'b26;
								}
							}
							if ((v65 < v72)) {
								(v26, v27) = (v65, v43);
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

/// `packed_perm`, called.
pub(super) unsafe fn iac4e731d5a718a47(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v36: R<2>;
	let mut v60: R<2>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v13 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v13 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 2])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `ch_negates_own`, called.
pub(super) unsafe fn iac5607dc4ee62a77(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v65: R<2>;
	let mut v88: u32;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: bool;
	let mut v81: bool;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v70: bool;
	let mut v71: R<2>;
	let mut v102: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((2624u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49, v50) = (v3, v39, v18, v8, 0u32);
			'l3: loop {
				'b12: {
					'b9: {
						v54 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v58 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((((v58.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v58 & 255u32)) == 255u32)) {
								'b13: {
									if ((v54 == v32)) {
										break 'b13;
									} else {
										v81 = icfc800bc31d75d97(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, a0, a1, a2, v54, v32);
										if v81 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v70 = if any(&v46) { true } else { v48 };
								v71 = orr_r(v49, v46);
								(v95, v96, v97) = (v71, v47, v70);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v88 = (((base_on(&v46, (a0.wrapping_add(((v47.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v93 = if any(&v46) { v47.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v88)))) } else { v47 };
					(v95, v96, v97) = (v49, v93, v48);
					break 'b12;
				}
				v98 = bic_r(v46, v95);
				v99 = any(&v98);
				if v99 {
					v102 = if any(&v98) { v50.wrapping_add(1u32) } else { v50 };
					if v99 {
						if ((v102 < v43)) {
							(v46, v47, v48, v49, v50) = (v98, v96, v97, v95, v102);
							continue 'l3;
						} else {
							(v63, v64) = (v95, v97);
							break 'b4;
						}
					} else {
						(v63, v64) = (v95, v97);
						break 'b4;
					}
				} else {
					(v63, v64) = (v95, v97);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v8, v18);
			break 'b4;
		}
	}
	v65 = bic_r(v3, v63);
	return (if any(&v65) { false } else { v64 });
}

/// `rr_child`, called.
pub(super) unsafe fn iac70ac22504fd2e2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i53598359ac37b58d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, splat(v15 as u32), splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i8aa7ea35888eb386(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v43, a0, a1, v18);
						v48 = bsl_r(v43, v47, v18);
						(v17, v18, v19, v20) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `probe_of`, called.
pub(super) unsafe fn iac89018542e8be7f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(6400), 368);
		v7 = fla((cx.fp as u64).wrapping_add(18176), 368);
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, a0, a1);
			v15 = fla((cx.fp as u64).wrapping_add(59904), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
			break 'b3;
		} else {
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v0, v8, a1);
			v19 = fla((cx.fp as u64).wrapping_add(59904), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
	v23 = fla((cx.fp as u64).wrapping_add(6704), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6704)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6680), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6664), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(30208), 368);
	cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(6400), &v0, 368);
	return ;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn iac8bf93e07674248(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v2) & 7] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v34 = lo::<2, 4>(shr64(v32, (32u64 as u32) % 64));
				v35 = lo::<2, 4>(v32);
				v40 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v43 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v40)), v35);
				v44 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, v43, 1u32);
				v45 = lo::<2, 4>(v44);
				v46 = cge_r(v45, splat(240u32 as u32));
				v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
				v50 = bic_r(v2, v49);
				v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
				v53 = sub_r(a3, v52);
				v55 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, sub_r(v43, v52), 1u32);
				v56 = lo::<2, 4>(v55);
				v58 = ceq_r(v56, splat(255u32 as u32));
				v59 = and_r(v2, v58);
				v60 = any(&v59);
				if v60 {
					v66 = i10fe3e6cda46b731(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v59, a0, a1, a2, 4u32, v53);
					v67 = bsl_r(v59, v66, v56);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			v71 = ceq_r(v70, splat(0u32 as u32));
			v74 = orr_r(v71, cgt_r(v70, v53));
			v75 = bic_r(v2, v74);
			v77 = bsl_r(v75, sub_r(v53, v70), splat(4294967295u32 as u32));
			v64 = v77;
			break 'b5;
		} else {
			v62 = i8083239cce0dc7bd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, v25, a3);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe fn iacd5e4ae8117b861(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn iad459fdf1b96b1f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v19: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v128: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v159: bool;
	let mut v191: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v203: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v260: R<4>;
	let mut v242: bool;
	let mut v251: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v323: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v335: R<4>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v358: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v348: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v427: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<4>;
	let mut v437: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<4>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v477: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v498: R<4>;
	let mut v499: R<2>;
	let mut v502: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v541: R<4>;
	let mut v544: R<4>;
	let mut v545: R<4>;
	let mut v551: R<4>;
	let mut v554: R<4>;
	let mut v557: R<4>;
	let mut v558: R<4>;
	'b5: {
		v8 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v33 = cat_w(a2, R([vdupq_n_u32(0); 2]));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v37 = add_r(a1, splat(4u32 as u32));
		v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v37), 1);
		v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
		v42 = add_r(a1, splat(24u32 as u32));
		v45 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v42), 1);
		v49 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v40, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v53 = cne_r(and_r(ge64(v41, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v54 = bic_r(v8, v53);
		v55 = bsl_w(v54, v49, splat64(18446744073709551615u64 as u64));
		v59 = cne_r(and_r(ceq_r(v36, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v60 = and_r(v8, v59);
		v61 = bic_r(v8, v59);
		v62 = bsl_w(v60, v45, splat64(0u64 as u64));
		v63 = any(&v61);
		if v63 {
			'b6: {
				v65 = add_r(a1, splat(48u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
				v70 = v68;
				v71 = (18446744073709551608u64 as u32);
				v72 = and_r(v65, splat(v71 as u32));
				v75 = bsl_r(v61, add_r(v72, mul_r(v70, splat(8u32 as u32))), splat(0u32 as u32));
				v79 = cne_r(and_r(ceq_r(v36, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v80 = and_r(v61, v79);
				v81 = bic_r(v61, v79);
				v82 = any(&v80);
				if v82 {
					v87 = mul64(v33, v41);
					v89 = lo::<2, 4>(shr64(v87, (6u64 as u32) % 64));
					v91 = and_r((lo::<2, 4>(v87)), splat(63u32 as u32));
					v93 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v93), 1);
					v97 = add_r(v93, splat(8u32 as u32));
					v100 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v80, v97), 1);
					v103 = shrv64(v96, and_r(lo::<2, 4>(cat_w(and_r(v91, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v104 = shl64(v100, (1u64 as u32) % 64);
					v112 = bsl_w(v80, add64(v45, and_r(orr_r(v103, shlv64(v104, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v91), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
					v115 = v112;
					break 'b6;
				} else {
					v115 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v116 = any(&v81);
				if v116 {
					'b14: {
						v121 = cne_r(and_r(ceq_r(v36, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v122 = and_r(v81, v121);
						v123 = bic_r(v81, v121);
						v124 = any(&v122);
						if v124 {
							'b15: {
								v130 = add_r(a1, splat(32u32 as u32));
								v133 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v130), 1);
								v134 = add_r(a1, splat(40u32 as u32));
								v137 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v122, v134), 1);
								v138 = bsl_w(v122, v137, splat64(0u64 as u64));
								v141 = sar64(v133, ((16i64 as i64) as u32) % 64);
								v142 = and_r(v133, splat64(65535u64 as u64));
								v143 = mul64(v33, v141);
								v147 = bsl_w(v122, add64(v143, shr64(mul64(v33, v142), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v149 = and_r(eq64(v41, splat64(0u64 as u64)), splat(1));
								v151 = bsl_w(v122, mul64(v33, v41), splat64(0u64 as u64));
								v153 = cne_r(v149, splat((0i64 as i32) as u32));
								v154 = bic_r(v122, v153);
								v155 = any(&v154);
								if v155 {
									v162 = lo::<2, 4>(shr64(v151, (6u64 as u32) % 64));
									v164 = and_r((lo::<2, 4>(v151)), splat(63u32 as u32));
									v166 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v169 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v166), 1);
									v170 = add_r(v166, splat(8u32 as u32));
									v173 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v170), 1);
									v176 = shrv64(v169, and_r(lo::<2, 4>(cat_w(and_r(v164, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
									v177 = shl64(v173, (1u64 as u32) % 64);
									v184 = bsl_w(v154, and_r(orr_r(v176, shlv64(v177, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v164), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55), splat64(0u64 as u64));
									v187 = v184;
									break 'b15;
								} else {
									v187 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v191 = bsl_w(v122, add64(add64(add64(v45, v147), v138), v187), splat64(0u64 as u64));
							v158 = v191;
							break 'b14;
						} else {
							v158 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v159 = any(&v123);
						if v159 {
							'b23: {
								v196 = cne_r(and_r(ceq_r(v36, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v197 = and_r(v123, v196);
								v198 = bic_r(v123, v196);
								v199 = any(&v197);
								if v199 {
									'b25: {
										v205 = add_r(a1, splat(12u32 as u32));
										v208 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v205), 1);
										v210 = bsl_w(v197, cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
										v215 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v210)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v219 = cne_r(and_r(ge64(v210, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v220 = bic_r(v197, v219);
										v222 = bsl_w(v197, bsl_w(v220, v215, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v223 = add_r(a1, splat(16u32 as u32));
										v226 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v223), 1);
										v227 = cat_w(v226, R([vdupq_n_u32(0); 2]));
										v228 = add_r(a1, splat(56u32 as u32));
										v231 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v228), 1);
										v233 = v231;
										v234 = and_r(v228, splat(v71 as u32));
										v237 = bsl_r(v197, add_r(v234, mul_r(v233, splat(8u32 as u32))), splat(0u32 as u32));
										v238 = bsl_w(v197, v227, splat64(0u64 as u64));
										if v199 {
											(v244, v245, v246, v247, v248, v249) = (v197, v238, splat64(0u64 as u64), splat64(0u64 as u64), splat64(0u64 as u64), v19);
											'l24: loop {
												'b35: {
													v251 = bsl_w(v244, sub64(v245, v246), v247);
													v255 = cne_r(and_r(lt64(splat64(1u64 as u64), v251), splat(1)), splat((0i64 as i32) as u32));
													v256 = and_r(v244, v255);
													v257 = bic_r(v244, v255);
													v258 = any(&v256);
													if v258 {
														v265 = add64(v246, shr64(v251, (1u64 as u32) % 64));
														v266 = mul64(v265, v210);
														v268 = lo::<2, 4>(shr64(v266, (6u64 as u32) % 64));
														v270 = and_r((lo::<2, 4>(v266)), splat(63u32 as u32));
														v272 = add_r(v237, R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
														v275 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v272), 1);
														v276 = add_r(v272, splat(8u32 as u32));
														v279 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v256, v276), 1);
														v282 = shrv64(v275, and_r(lo::<2, 4>(cat_w(and_r(v270, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
														v283 = shl64(v279, (1u64 as u32) % 64);
														v293 = cne_r(and_r(ge64(v33, and_r(orr_r(v282, shlv64(v283, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v270), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v222)), splat(1)), splat((0i64 as i32) as u32));
														v294 = bic_r(v256, v293);
														v295 = bsl_w(v294, v246, v265);
														v296 = bsl_w(v294, v265, v245);
														v297 = bsl_w(v256, v295, v246);
														v298 = bsl_w(v256, v296, v245);
														(v301, v302) = (v297, v298);
														break 'b35;
													} else {
														(v301, v302) = (v246, v245);
														break 'b35;
													}
												}
												v303 = bsl_w(v257, v301, v248);
												v304 = orr_r(v249, v257);
												v305 = bic_r(v244, v304);
												v306 = any(&v305);
												if v306 {
													(v244, v245, v246, v247, v248, v249) = (v305, v302, v301, v251, v303, v304);
													continue 'l24;
												} else {
													v260 = v303;
													break 'b25;
												}
											}
										} else {
											v260 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v199 {
										v310 = mul64(v260, v41);
										v312 = lo::<2, 4>(shr64(v310, (6u64 as u32) % 64));
										v314 = and_r((lo::<2, 4>(v310)), splat(63u32 as u32));
										v316 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v319 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v316), 1);
										v320 = add_r(v316, splat(8u32 as u32));
										v323 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v197, v320), 1);
										v326 = shrv64(v319, and_r(lo::<2, 4>(cat_w(and_r(v314, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v327 = shl64(v323, (1u64 as u32) % 64);
										v335 = bsl_w(v197, add64(v45, and_r(orr_r(v326, shlv64(v327, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v314), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
										v241 = v335;
										break 'b23;
									} else {
										v241 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v241 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v242 = any(&v198);
								if v242 {
									'b36: {
										v341 = cne_r(and_r(ceq_r(v36, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v342 = and_r(v198, v341);
										v343 = bic_r(v198, v341);
										v344 = any(&v342);
										if v344 {
											v350 = add_r(a1, splat(12u32 as u32));
											v353 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v350), 1);
											v354 = cat_w(v353, R([vdupq_n_u32(0); 2]));
											v358 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v353, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v362 = cne_r(and_r(ge64(v354, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v363 = bic_r(v342, v362);
											v364 = bsl_w(v363, v358, splat64(18446744073709551615u64 as u64));
											v365 = mul64(v33, v354);
											v367 = lo::<2, 4>(shr64(v365, (6u64 as u32) % 64));
											v369 = and_r((lo::<2, 4>(v365)), splat(63u32 as u32));
											v371 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v367.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v374 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v371), 1);
											v375 = add_r(v371, splat(8u32 as u32));
											v378 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v375), 1);
											v381 = shrv64(v374, and_r(lo::<2, 4>(cat_w(and_r(v369, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v382 = shl64(v378, (1u64 as u32) % 64);
											v388 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v369), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v364);
											v389 = add_r(a1, splat(56u32 as u32));
											v392 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v389), 1);
											v394 = v392;
											v395 = and_r(v389, splat(v71 as u32));
											v397 = add_r(v395, mul_r(v394, splat(8u32 as u32)));
											v398 = mul64(v388, v41);
											v400 = lo::<2, 4>(shr64(v398, (6u64 as u32) % 64));
											v402 = and_r((lo::<2, 4>(v398)), splat(63u32 as u32));
											v404 = add_r(v397, R(core::array::from_fn(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v407 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v404), 1);
											v408 = add_r(v404, splat(8u32 as u32));
											v411 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v342, v408), 1);
											v414 = shrv64(v407, and_r(lo::<2, 4>(cat_w(and_r(v402, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v415 = shl64(v411, (1u64 as u32) % 64);
											v423 = bsl_w(v342, add64(v45, and_r(orr_r(v414, shlv64(v415, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v402), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55)), splat64(0u64 as u64));
											v426 = v423;
											break 'b36;
										} else {
											v426 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v427 = any(&v343);
										if v427 {
											v429 = add_r(a1, splat(12u32 as u32));
											v432 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v429), 1);
											v433 = cat_w(v432, R([vdupq_n_u32(0); 2]));
											v437 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v432, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v441 = cne_r(and_r(ge64(v433, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v442 = bic_r(v343, v441);
											v443 = bsl_w(v442, v437, splat64(18446744073709551615u64 as u64));
											v444 = add_r(a1, splat(16u32 as u32));
											v447 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v444), 1);
											v448 = cat_w(v447, R([vdupq_n_u32(0); 2]));
											v449 = add_r(a1, splat(56u32 as u32));
											v452 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v449), 1);
											v454 = v452;
											v455 = and_r(v449, splat(v71 as u32));
											v457 = add_r(v455, mul_r(v454, splat(8u32 as u32)));
											v462 = shl64(add64(shr64(add64(mul64(v448, v41), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v463 = shr64(v33, (7u64 as u32) % 64);
											v464 = mul64(v463, v41);
											v466 = lo::<2, 4>(shr64(v464, (6u64 as u32) % 64));
											v468 = and_r((lo::<2, 4>(v464)), splat(63u32 as u32));
											v470 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v466.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v473 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v470), 1);
											v474 = add_r(v470, splat(8u32 as u32));
											v477 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v474), 1);
											v480 = shrv64(v473, and_r(lo::<2, 4>(cat_w(and_r(v468, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v481 = shl64(v477, (1u64 as u32) % 64);
											v487 = and_r(orr_r(v480, shlv64(v481, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v468), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v55);
											v489 = add64(v462, mul64(v463, v433));
											v491 = lo::<2, 4>(shr64(v489, (6u64 as u32) % 64));
											v493 = and_r((lo::<2, 4>(v489)), splat(63u32 as u32));
											v495 = add_r(v457, R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v498 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v495), 1);
											v499 = add_r(v495, splat(8u32 as u32));
											v502 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v499), 1);
											v505 = shrv64(v498, and_r(lo::<2, 4>(cat_w(and_r(v493, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v506 = shl64(v502, (1u64 as u32) % 64);
											v512 = and_r(orr_r(v505, shlv64(v506, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v493), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v443);
											v513 = and_r(v512, splat64(127u64 as u64));
											v514 = shr64(v512, (7u64 as u32) % 64);
											v517 = add64(v514, mul64(and_r(v33, splat64(127u64 as u64)), v513));
											v522 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v513)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v526 = cne_r(and_r(ge64(v513, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v527 = bic_r(v343, v526);
											v528 = bsl_w(v527, v522, splat64(18446744073709551615u64 as u64));
											v530 = lo::<2, 4>(shr64(v517, (6u64 as u32) % 64));
											v532 = and_r((lo::<2, 4>(v517)), splat(63u32 as u32));
											v534 = add_r(v75, R(core::array::from_fn(|r| vshlq_u32(v530.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v537 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v534), 1);
											v538 = add_r(v534, splat(8u32 as u32));
											v541 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v343, v538), 1);
											v544 = shrv64(v537, and_r(lo::<2, 4>(cat_w(and_r(v532, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v545 = shl64(v541, (1u64 as u32) % 64);
											v551 = and_r(orr_r(v544, shlv64(v545, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v532), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v528);
											v554 = bsl_w(v343, add64(add64(v45, v487), v551), v426);
											v557 = v554;
											break 'b41;
										} else {
											v557 = v426;
											break 'b41;
										}
									}
									v558 = bsl_w(v198, v557, v241);
									v347 = v558;
									break 'b34;
								} else {
									v347 = v241;
									break 'b34;
								}
							}
							v348 = bsl_w(v123, v347, v158);
							v202 = v348;
							break 'b20;
						} else {
							v202 = v158;
							break 'b20;
						}
					}
					v203 = bsl_w(v81, v202, v115);
					v127 = v203;
					break 'b11;
				} else {
					v127 = v115;
					break 'b11;
				}
			}
			v128 = bsl_w(v61, v127, v62);
			v85 = v128;
			break 'b5;
		} else {
			v85 = v62;
			break 'b5;
		}
	}
	return v85;
}

/// `wv_present`, called.
pub(super) unsafe fn iad5cfa23c7f3b55c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v167: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = ie279d6ec452a349f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, splat(0u32 as u32));
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(v83, v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((cx.fp as u64).wrapping_add(9728), 128);
							v105 = add64(v102, mul64(cat_w(v83, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64)));
							v106 = ie279d6ec452a349f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v98, a0, a1, a3, a5, a6, v83);
							sta_u64(v105, v98, v106);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v113 = bsl_r(v108, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83) = (v108, v113);
								continue 'l16;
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
				v86 = fla((cx.fp as u64).wrapping_add(9728), 128);
				v87 = i0701626d1286f218(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v118 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v119 = and_r(v93, v118);
					v121 = bsl_r(v119, ceq_r(v80, R([vdupq_n_u32(0); 2])), v91);
					v122 = orr_r(v92, v119);
					v123 = bic_r(v93, v122);
					v124 = any(&v123);
					if v124 {
						'b30: {
							v128 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v129 = a7;
							v130 = and_r(v123, v129);
							v131 = any(&v130);
							if v131 {
								v135 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v138 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v135), 1);
								v140 = bsl_r(v130, cge_r(v128, v138), a7);
								v143 = v140;
								break 'b30;
							} else {
								v143 = a7;
								break 'b30;
							}
						}
						'b33: {
							v144 = v143;
							v145 = and_r(v123, v144);
							v146 = any(&v145);
							if v146 {
								v150 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v153 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v145, v150), 1);
								v155 = bsl_r(v145, clt_r(v128, v153), v143);
								v158 = v155;
								break 'b33;
							} else {
								v158 = v143;
								break 'b33;
							}
						}
						'b38: {
							v159 = v158;
							v160 = and_r(v123, v159);
							v161 = any(&v160);
							if v161 {
								'b39: {
									v163 = (v29 == 2u32);
									if v163 {
										v170 = bsl_r(v160, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v163 { u32::MAX } else { 0 }));
										v173 = v170;
										break 'b39;
									} else {
										v173 = splat(if v163 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v175 = and_r(v173, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v176 = v175;
									v177 = bic_r(v160, v176);
									v178 = any(&v177);
									if v178 {
										v180 = add_r(splat(v40 as u32), a4);
										v184 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v177, v180), 4);
										v185 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v177, a0, v184);
										v187 = lda_u64(add64(v185, splat64(600u64 as u64)), v177);
										v193 = lda_u32(add64(v185, add64(v187, cat_w(mul_r(splat(4u32 as u32), v128), R([vdupq_n_u32(0); 2])))), v177);
										v195 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v193.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v198 = v195;
										break 'b42;
									} else {
										v198 = v175;
										break 'b42;
									}
								}
								v199 = bsl_r(v160, v198, v158);
								v166 = v199;
								break 'b38;
							} else {
								v166 = v158;
								break 'b38;
							}
						}
						v167 = bsl_r(v123, v166, v121);
						v69 = v167;
						break 'b11;
					} else {
						v69 = v121;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `po_admitted`, called.
pub(super) unsafe fn iadc993f6e7b47ad2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v54: R<2>;
	let mut v60: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v113: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = i425d04d246532f97(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i5a379e881707ef09(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla((cx.fp as u64).wrapping_add(10240), 368);
			v46 = (cx.fp as u64).wrapping_add(22016);
			i321f90f0b5fc4a94(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64).wrapping_add(66560);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(10240), iota(0), 368), [(v46 as u64); 8], &v35, 368);
			v51 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59) = (v35, v51, v34, splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v60 = any(&v56);
					if v60 {
						v68 = cne_r(v57, splat(4294967295u32 as u32));
						v69 = and_r(v56, v68);
						v70 = any(&v69);
						if v70 {
							'b17: {
								v73 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, a0, v20, v57);
								v74 = fla((cx.fp as u64).wrapping_add(42240), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, a0, v73);
								v76 = fla((cx.fp as u64).wrapping_add(54272), 80);
								cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v69, 80);
								v78 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v69, v74, v57, splat(2u32 as u32));
								v80 = ne64(v78, v38);
								v81 = and_r(v69, v80);
								v82 = bic_r(v69, v81);
								v83 = bic_r(v82, v58);
								v84 = any(&v83);
								if v84 {
									'b18: {
										v87 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v20, v57);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v87);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v83, 80);
										v90 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, v74, v57, splat(3u32 as u32));
										v91 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v20, v57);
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, a0, v91);
										cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v83, 80);
										v94 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v83, v74, v57, splat(4u32 as u32));
										v95 = eq64(v90, splat64(v41 as u64));
										v96 = eq64(v90, splat64(v44 as u64));
										v97 = v96;
										v98 = and_r(v83, v97);
										v99 = bic_r(v83, v97);
										v100 = any(&v98);
										if v100 {
											v108 = i64fd276a7e5c5b4f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v98, a0, a1, v94, a3);
											v109 = and_r(v108, splat(1));
											v112 = v109;
											break 'b18;
										} else {
											v112 = splat(v18 as u32);
											break 'b18;
										}
									}
									'b23: {
										v113 = any(&v99);
										if v113 {
											v115 = i3876c4dd7fa5989f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v99, a0, a1, a2, a3, true, v95, v94);
											v117 = bsl_r(v99, and_r(v115, splat(1)), v112);
											v120 = v117;
											break 'b23;
										} else {
											v120 = v112;
											break 'b23;
										}
									}
									v121 = cne_r(v120, R([vdupq_n_u32(0); 2]));
									v122 = i3876c4dd7fa5989f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v83, a0, a1, a2, a3, false, v95, v94);
									v124 = orr_r(v122, and_r(v96, v121));
									v127 = and_r(ceq_r(v121, R([vdupq_n_u32(0); 2])), v124);
									v128 = and_r(v83, v127);
									v129 = bsl_r(v128, splat(if false { u32::MAX } else { 0 }), v59);
									v130 = orr_r(v58, v128);
									(v103, v104) = (v130, v129);
									break 'b17;
								} else {
									(v103, v104) = (v58, v59);
									break 'b17;
								}
							}
							v105 = bic_r(v69, v103);
							v106 = any(&v105);
							if v106 {
								v132 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v105, v45);
								v133 = bsl_r(v105, v132, v57);
								(v56, v57, v58, v59) = (v105, v133, v103, v104);
								continue 'l6;
							} else {
								(v62, v63) = (v103, v104);
								break 'b12;
							}
						} else {
							(v62, v63) = (v58, v59);
							break 'b12;
						}
					} else {
						(v62, v63) = (v58, v59);
						break 'b12;
					}
				}
				v64 = bic_r(v35, v62);
				v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v63);
				v54 = v65;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn iae090e93776e0e91(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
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
	let mut v99: R<4>;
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
					v99 = i2d08d9cbfbc59364(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, splat64(a0 as u64), splat(v55.wrapping_add(40u32) as u32), splat(v97 as u32), splat(a3 as u32));
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i08408ede27728d16(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, splat(a1.wrapping_add(40u32) as u32), splat(v30 as u32), splat(a3 as u32));
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn iaeaf1dcf030cfc6c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i8f64d356b2b4fffc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `blooms_n`, called.
pub(super) unsafe fn iaeb14eca4664f5aa(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(v19, v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v19, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v45 = bsl_r(v27, add_r(v19, splat(1u32 as u32)), v19);
							(v18, v19, v20) = (v27, v45, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn iaede6246965e1025(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `wv_given`, called.
pub(super) unsafe fn iaf16bd627941cf98(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	'b5: {
		v4 = k;
		v26 = (l64(a0)[first(&v4) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = add64(a0, splat64(184u64 as u64));
				v38 = lda_u64(v37, v4);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v4);
				v44 = lda_u32(add64(v40, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v45 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v38, v44);
				v46 = ceq_r(v45, splat(4294967295u32 as u32));
				v47 = v46;
				v48 = bic_r(v4, v47);
				v49 = any(&v48);
				if v49 {
					v55 = add64(a0, splat64(192u64 as u64));
					v56 = lda_u64(v55, v48);
					v57 = lda_u64(v55, v48);
					v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v48);
					v61 = lda_u32(add64(v57, splat64(324u64 as u64)), v48);
					v68 = lda_u32(add64(v56, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, v59), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v75 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v68), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v77 = bsl_r(v48, cne_r(v75, v45), v46);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v46;
					break 'b6;
				}
			}
			'b9: {
				v81 = v80;
				v82 = bic_r(v4, v81);
				v83 = any(&v82);
				if v83 {
					v85 = add64(a0, splat64(208u64 as u64));
					v86 = add64(a0, splat64(192u64 as u64));
					v87 = lda_u64(v86, v82);
					v88 = lda_u64(v86, v82);
					v90 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v92 = lda_u32(add64(v88, splat64(324u64 as u64)), v82);
					v99 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, v90), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v82);
					v100 = i997a9f7b10b11140(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v82, v85, v99);
					v102 = bsl_r(v82, ceq_r(v100, R([vdupq_n_u32(0); 2])), v80);
					v105 = v102;
					break 'b9;
				} else {
					v105 = v80;
					break 'b9;
				}
			}
			v106 = v105;
			v107 = and_r(v4, v106);
			v108 = bic_r(v4, v107);
			v109 = any(&v108);
			if v109 {
				v111 = lda_u64(v37, v108);
				v118 = lda_u32(add64(v111, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v45), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v119 = add64(a0, splat64(192u64 as u64));
				v120 = lda_u64(v119, v108);
				v121 = lda_u64(v119, v108);
				v123 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
				v125 = lda_u32(add64(v121, splat64(324u64 as u64)), v108);
				v132 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v125, v123), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v134 = ceq_r(v118, splat(4294967295u32 as u32));
				v135 = and_r(v108, v134);
				v136 = orr_r(v107, v135);
				v137 = bic_r(v108, v136);
				v138 = any(&v137);
				if v138 {
					(v143, v144, v145, v146) = (v137, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v136);
					'l14: loop {
						'b19: {
							v147 = any(&v143);
							if v147 {
								v154 = lda_u64(v39, v143);
								v158 = lda_u32(add64(v154, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
								v160 = clt_r(v144, v158);
								v161 = and_r(v143, v160);
								v162 = any(&v161);
								if v162 {
									'b22: {
										v168 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v144))));
										v169 = lda_u64(v39, v161);
										v172 = lda_u32(add64(v169, cat_w(v168, R([vdupq_n_u32(0); 2]))), v161);
										v173 = ceq_r(v172, splat(3u32 as u32));
										v174 = v173;
										v175 = and_r(v161, v174);
										v176 = any(&v175);
										if v176 {
											v179 = lda_u64(v37, v175);
											v180 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v179, v45, v118, v132, v144);
											v181 = lda_u64(v37, v175);
											v182 = lda_u64(v39, v175);
											v186 = lda_u32(add64(v182, cat_w(add_r(v168, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
											v189 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v181, v45, v118, v132, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v191 = bsl_r(v175, ne64(v180, v189), v173);
											v194 = v191;
											break 'b22;
										} else {
											v194 = v173;
											break 'b22;
										}
									}
									'b27: {
										v195 = v194;
										v196 = and_r(v161, v195);
										v197 = bsl_r(v196, splat(if false { u32::MAX } else { 0 }), v145);
										v198 = orr_r(v146, v196);
										v199 = bic_r(v161, v198);
										v200 = any(&v199);
										if v200 {
											'b28: {
												v202 = ceq_r(v172, splat(4u32 as u32));
												v204 = orr_r(v202, ceq_r(v172, splat(5u32 as u32)));
												v205 = v204;
												v206 = and_r(v199, v205);
												v207 = any(&v206);
												if v207 {
													v215 = lda_u64(v37, v206);
													v216 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v206, a0, v215, v45, v118, v132, v144);
													v217 = lda_u64(v39, v206);
													v221 = lda_u32(add64(v217, cat_w(add_r(v168, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v222 = cat_w(v221, R([vdupq_n_u32(0); 2]));
													v226 = lda_u32(add64(v217, cat_w(add_r(v168, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v232 = bsl_r(v206, ne64(v216, orr_r(v222, shl64(cat_w(v226, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v204);
													v235 = v232;
													break 'b28;
												} else {
													v235 = v204;
													break 'b28;
												}
											}
											v236 = v235;
											v237 = and_r(v199, v236);
											v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v197);
											v239 = orr_r(v198, v237);
											(v210, v211) = (v239, v238);
											break 'b27;
										} else {
											(v210, v211) = (v198, v197);
											break 'b27;
										}
									}
									v212 = bic_r(v161, v210);
									v213 = any(&v212);
									if v213 {
										v242 = bsl_r(v212, add_r(v144, splat(1u32 as u32)), v144);
										(v143, v144, v145, v146) = (v212, v242, v211, v210);
										continue 'l14;
									} else {
										(v149, v150) = (v210, v211);
										break 'b19;
									}
								} else {
									(v149, v150) = (v146, v145);
									break 'b19;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b19;
							}
						}
						v151 = bic_r(v137, v149);
						v152 = bsl_r(v151, splat(if true { u32::MAX } else { 0 }), v150);
						v53 = v152;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i18f5be7241d2e39e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `clif_f16_width`, called.
pub(super) unsafe fn iaf628212e35bb8a7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v36: R<2>;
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
			v29 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))))), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

