//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_size_inner`, called.
pub(super) unsafe fn ied9e0ae86fd1d1d3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v158: u32;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v190: bool;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v185: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v219: u32;
	let mut v220: u64;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v248: R<2>;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 39424);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v7, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v7, v102);
		v104 = bic_r(v7, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v104, v57, v120);
			v122 = (((v74 as u64)) as *const u32).read_unaligned();
			(v125, v126, v127, v128) = (v104, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v129 = any(&v125);
					if v129 {
						v135 = (((v118.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v137 = clt_r(v126, splat(v135 as u32));
						v138 = and_r(v125, v137);
						v139 = any(&v138);
						if v139 {
							'b20: {
								v142 = v118.wrapping_add(324u64);
								v143 = (((v142 as u64)) as *const u32).read_unaligned();
								v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v126), splat(3u32 as u32))));
								v150 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v138, v147), 1);
								v153 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v150.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
								v154 = and_r(v138, v153);
								v155 = any(&v154);
								if v155 {
									v158 = (((v142 as u64)) as *const u32).read_unaligned();
									v162 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v158 as u32), v126), splat(0u32 as u32))));
									v165 = ld_u32((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v154, v162), 1);
									v166 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v154, splat64(v121 as u64), v165, splat(v122 as u32));
									v167 = add_r(v166, splat(8u32 as u32));
									v170 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v154, v167), 1);
									v172 = bsl_r(v154, add_r(v127, splat(1u32 as u32)), v127);
									v174 = cgt_r(v170, v128);
									v175 = and_r(v154, v174);
									v176 = bsl_r(v175, v170, v128);
									(v179, v180) = (v172, v176);
									break 'b20;
								} else {
									(v179, v180) = (v127, v128);
									break 'b20;
								}
							}
							v181 = bic_r(v138, v103);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v126, splat(1u32 as u32)), v126);
								(v125, v126, v127, v128) = (v181, v185, v179, v180);
								continue 'l11;
							} else {
								(v131, v132) = (v179, v180);
								break 'b16;
							}
						} else {
							(v131, v132) = (v127, v128);
							break 'b16;
						}
					} else {
						(v131, v132) = (v127, v128);
						break 'b16;
					}
				}
				(v188, v189) = (v104, splat(16u32 as u32));
				'l19: loop {
					'b27: {
						v190 = any(&v188);
						if v190 {
							v208 = clt_r(v189, mul_r(splat(2u32 as u32), v131));
							v209 = and_r(v188, v208);
							v210 = any(&v209);
							if v210 {
								v214 = bsl_r(v209, mul_r(v189, splat(2u32 as u32)), v189);
								v215 = bic_r(v209, v103);
								(v188, v189) = (v215, v214);
								continue 'l19;
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v193 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v189));
					v198 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v104, v82, 4u32, cat_w(add_r(v193, mul_r(mul_r(splat(8u32 as u32), v132), v189)), R([vdupq_n_u32(0); 2])));
					v200 = ceq_r(v198, R([vdupq_n_u32(0); 2]));
					v201 = and_r(v104, v200);
					v202 = orr_r(v103, v201);
					v203 = bic_r(v104, v202);
					v204 = any(&v203);
					if v204 {
						v219 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v220 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v203, v57, v219);
						(((v220.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v189)[last(&v203)] as u32));
						(((v220.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v132)[last(&v203)] as u32));
						(v227, v228) = (v203, splat(0u32 as u32));
						'l30: loop {
							v229 = any(&v227);
							if v229 {
								v233 = clt_r(v228, mul_r(splat(4u32 as u32), v189));
								v234 = and_r(v227, v233);
								v235 = any(&v234);
								if v235 {
									v239 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v228));
									{ let i = words2(v239); stj_u32(v234, splat(0u32 as u32), |j| ((0u64.wrapping_add((v220 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v243 = bic_r(v234, v202);
									v244 = any(&v243);
									if v244 {
										v248 = bsl_r(v243, add_r(v228, splat(1u32 as u32)), v228);
										(v227, v228) = (v243, v248);
										continue 'l30;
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
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_width`, called.
pub(super) unsafe fn ieda640e9c86ea1a8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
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
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0)] as u64);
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

/// `wv_xknown`, called.
pub(super) unsafe fn iedfe07ce980ff43d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v25 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v26 = add64(a0, splat64(176u64 as u64));
				v27 = lda_u64(v26, v1);
				v28 = cat_w(v25, R([vdupq_n_u32(0); 2]));
				v30 = lda_u32(add64(v27, v28), v1);
				v32 = ceq_r(v30, splat(1u32 as u32));
				v33 = and_r(v1, v32);
				v34 = any(&v33);
				if v34 {
					v40 = iee9889fa9efd21db(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, a2);
					v41 = cne_r(v40, splat(4294967295u32 as u32));
					(v44, v45) = (v33, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(if v11 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ceq_r(v30, splat(2u32 as u32));
				v50 = v49;
				v51 = and_r(v46, v50);
				v52 = lda_u64(v26, v51);
				v56 = lda_u32(add64(v52, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v57 = and_r(v56, splat(255u32 as u32));
				v59 = lda_u32(add64(a0, splat64(256u64 as u64)), v51);
				v62 = and_r(v49, ceq_r(v57, v59));
				v63 = and_r(v46, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v45);
				v65 = orr_r(v44, v63);
				v66 = bic_r(v46, v65);
				v67 = any(&v66);
				if v67 {
					v70 = lda_u64(v26, v66);
					v72 = lda_u32(add64(v70, v28), v66);
					v73 = ceq_r(v72, splat(2u32 as u32));
					v75 = orr_r(v73, ceq_r(v72, splat(4u32 as u32)));
					v78 = bsl_r(v66, orr_r(v75, ceq_r(v72, splat(5u32 as u32))), v64);
					v38 = v78;
					break 'b5;
				} else {
					v38 = v64;
					break 'b5;
				}
			} else {
				v38 = v45;
				break 'b5;
			}
		} else {
			v36 = i68e8e12a63068b07(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `text_hex`, called.
pub(super) unsafe fn iee07d921e64ab065(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v103: R<2>;
	'b5: {
		v4 = k;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = any(&v19);
		if v20 {
			v22 = clt_r(a1, a2);
			v23 = v22;
			v24 = and_r(v4, v23);
			v27 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v24);
			v31 = and_r(v22, ceq_r(v27, splat((43i64 as i32) as u32)));
			v32 = and_r(v4, v31);
			v34 = bsl_r(v32, add_r(a1, splat(1u32 as u32)), a1);
			v36 = ceq_r(v34, a2);
			v37 = and_r(v4, v36);
			v38 = bic_r(v4, v37);
			v39 = any(&v38);
			if v39 {
				(v47, v48, v49, v50, v51) = (v38, v34, splat(4294967295u32 as u32), v37, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v52 = any(&v47);
						if v52 {
							v62 = clt_r(v48, a2);
							v63 = and_r(v47, v62);
							v64 = any(&v63);
							if v64 {
								v69 = lda_u8(add64(a0, cat_w(v48, R([vdupq_n_u32(0); 2]))), v63);
								v70 = v69;
								v71 = sub_r(v70, splat(48u32 as u32));
								v73 = clt_r(v71, splat(10u32 as u32));
								v74 = bic_r(v63, v73);
								v76 = sub_r(orr_r(v70, splat(32u32 as u32)), splat(97u32 as u32));
								v78 = clt_r(v76, splat(6u32 as u32));
								v79 = bic_r(v74, v78);
								v82 = bsl_r(v74, bsl_r(v79, splat(16u32 as u32), add_r(v76, splat(10u32 as u32))), v71);
								v84 = ceq_r(v82, splat(16u32 as u32));
								v85 = and_r(v63, v84);
								v86 = bsl_r(v85, splat(4294967295u32 as u32), v49);
								v87 = orr_r(v50, v85);
								v88 = bic_r(v63, v87);
								v89 = mul64(v51, splat64(16u64 as u64));
								v92 = bsl_w(v88, add64(v89, cat_w(v82, R([vdupq_n_u32(0); 2]))), v51);
								v94 = lt64(splat64(4294967295u64 as u64), v92);
								v95 = and_r(v88, v94);
								v96 = bsl_r(v95, splat(4294967295u32 as u32), v86);
								v97 = orr_r(v87, v95);
								v98 = bic_r(v63, v97);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v48, splat(1u32 as u32)), v48);
									(v47, v48, v49, v50, v51) = (v98, v103, v96, v97, v92);
									continue 'l6;
								} else {
									(v54, v55, v56) = (v97, v92, v96);
									break 'b11;
								}
							} else {
								(v54, v55, v56) = (v50, v51, v49);
								break 'b11;
							}
						} else {
							(v54, v55, v56) = (v50, v51, v49);
							break 'b11;
						}
					}
					v57 = bic_r(v38, v54);
					v59 = bsl_r(v57, (lo::<2, 4>(v55)), v56);
					v43 = v59;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i8fc7418562f9f219(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `cache_find`, called.
pub(super) unsafe fn iee7091dca8a6c27d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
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
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i841cc3a58685a791(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, splat64(a3 as u64));
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wv_pcol`, called.
pub(super) unsafe fn iee9889fa9efd21db(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v93: R<2>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(260u64 as u64));
			v21 = lda_u32(v20, v0);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v0, v23);
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				(v34, v35, v36, v37) = (v25, splat(0u32 as u32), splat(4294967295u32 as u32), v24);
				'l6: loop {
					'b11: {
						v38 = any(&v34);
						if v38 {
							v45 = add64(a0, splat64(176u64 as u64));
							v46 = lda_u64(v45, v34);
							v47 = lda_u32(v20, v34);
							v51 = lda_u32(add64(v46, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
							v53 = clt_r(v35, v51);
							v54 = and_r(v34, v53);
							v55 = any(&v54);
							if v55 {
								v58 = lda_u32(v20, v54);
								v62 = add_r(v58, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v35))));
								v63 = lda_u64(v45, v54);
								v67 = lda_u32(add64(v63, cat_w(add_r(v62, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v54);
								v68 = lda_u64(v45, v54);
								v71 = lda_u32(add64(v68, cat_w(v62, R([vdupq_n_u32(0); 2]))), v54);
								v72 = ceq_r(v71, splat(2u32 as u32));
								v73 = v72;
								v74 = and_r(v54, v73);
								v75 = and_r(v67, splat(255u32 as u32));
								v77 = lda_u32(add64(a0, splat64(276u64 as u64)), v74);
								v79 = and_r(v72, ceq_r(v75, v77));
								v84 = and_r(v79, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v67.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(a1 as u32)));
								v85 = and_r(v54, v84);
								v86 = bsl_r(v85, v35, v36);
								v87 = orr_r(v37, v85);
								v88 = bic_r(v54, v87);
								v89 = any(&v88);
								if v89 {
									v93 = bsl_r(v88, add_r(v35, splat(1u32 as u32)), v35);
									(v34, v35, v36, v37) = (v88, v93, v86, v87);
									continue 'l6;
								} else {
									(v40, v41) = (v87, v86);
									break 'b11;
								}
							} else {
								(v40, v41) = (v37, v36);
								break 'b11;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b11;
						}
					}
					v42 = bic_r(v25, v40);
					v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
					v30 = v43;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i2e2bf1a5279966c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1);
			v30 = splat(v28 as u32);
			break 'b5;
		}
	}
	return v30;
}

/// `px_insert`, called.
pub(super) unsafe fn ieea7f061766ec529(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v91: R<2>;
	let mut v101: R<2>;
	v0 = k;
	v14 = (l64(a0)[first(&v0)] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v0, v16);
	v18 = (l64(a3)[first(&v0)] as u64);
	v20 = eq64(a3, splat64(v18 as u64));
	v21 = bic_r(v0, v20);
	v22 = orr_r(v17, v21);
	v23 = any(&v22);
	if v23 {
		v26 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v29 = lda_u32(add64(a0, cat_w(v26, R([vdupq_n_u32(0); 2]))), v0);
		(v33, v34) = (v0, splat(0u32 as u32));
		'l3: loop {
			v35 = any(&v33);
			if v35 {
				v38 = clt_r(v34, v29);
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v43 = add_r(v26, splat(4u32 as u32));
						v44 = mul_r(splat(5u32 as u32), v34);
						v50 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v39);
						v52 = cne_r(v50, a2);
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v53);
						v55 = any(&v54);
						if v55 {
							v63 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v54);
							v69 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v54);
							v75 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v54);
							v76 = i6304659c326b8eb8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v54, a3, a4, a2, v63);
							v83 = add64(a0, cat_w(add_r(v75, mul_r(splat(4u32 as u32), and_r(and_r(v76, sub_r(v69, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
							v85 = { let a = l64(v83); let xs = words2(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v54); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v91 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v54);
							sta_u32(add64(a0, cat_w(add_r(v91, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v54, v85);
							break 'b10;
						} else {
							break 'b10;
						}
					}
					if v40 {
						v101 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v39, v101);
						continue 'l3;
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
		i5add725fcecb9f99(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2, v18, a4);
		return ;
	}
}

/// `one_level`, called.
pub(super) unsafe fn ieeb66e65c3a37044(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v66: R<2>;
	let mut v82: R<2>;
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
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v135: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v147: R<2>;
	let mut v153: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v166: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v172: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v174: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v30 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v31 = v30.wrapping_sub(1u32);
	v33 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
	v36 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v3, v33), 1);
	v37 = add_r(a2, splat(1u32 as u32));
	v38 = i051497f9665e3d26(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v19, v31);
	(v40, v41) = (v3, a2);
	'l1: loop {
		'b6: {
			v42 = any(&v40);
			if v42 {
				'b7: {
					v44 = cgt_r(v41, splat(0u32 as u32));
					v45 = v44;
					v46 = and_r(v40, v45);
					v47 = any(&v46);
					if v47 {
						v52 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), sub_r(v41, splat(1u32 as u32))));
						v55 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v46, v52), 1);
						v56 = i13fe4f27b8c30e75(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v46, a0, v38, v31, v55, v36);
						v57 = bsl_r(v46, v56, v44);
						v60 = v57;
						break 'b7;
					} else {
						v60 = v44;
						break 'b7;
					}
				}
				v61 = v60;
				v62 = and_r(v40, v61);
				v63 = any(&v62);
				if v63 {
					v66 = bsl_r(v62, sub_r(v41, splat(1u32 as u32)), v41);
					(v40, v41) = (v62, v66);
					continue 'l1;
				} else {
					(v69, v70) = (v3, v37);
					break 'b6;
				}
			} else {
				(v69, v70) = (v3, v37);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v71 = any(&v69);
				if v71 {
					'b15: {
						v74 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v75 = clt_r(v70, splat(v74 as u32));
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v82 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), v70));
							v85 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v77, v82), 1);
							v86 = i13fe4f27b8c30e75(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v77, a0, v38, v31, v85, v36);
							v87 = bsl_r(v77, v86, v75);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v75;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v69, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v70);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v120 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v100));
							v123 = ld_u32(base_on(&v118, 0u64.wrapping_add((v20 as u64))), ix_on(v118, v120), 1);
							v126 = and_r(v116, ceq_r(v123, splat(1u32 as u32)));
							v127 = and_r(v112, v126);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v101);
							v129 = orr_r(v102, v127);
							v130 = bic_r(v112, v129);
							v131 = any(&v130);
							if v131 {
								v135 = bsl_r(v130, add_r(v100, splat(1u32 as u32)), v100);
								(v99, v100, v101, v102) = (v130, v135, v128, v129);
								continue 'l14;
							} else {
								(v105, v106) = (v129, v128);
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
				'b28: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						v138 = fla(cx.fp as u64 + 10496, 368);
						v139 = fla(cx.fp as u64 + 22272, 368);
						i194102003c17d47e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v107, a0, v26, v28, v36, v38, v31);
						v141 = fla(cx.fp as u64 + 66560, 368);
						cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 66560), iota(0), 368), &v107, 368);
						cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v107, 368);
						v144 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v107, v138);
						(v149, v150, v151, v152) = (v107, v144, v105, v106);
						'l27: loop {
							'b33: {
								v153 = any(&v149);
								if v153 {
									v161 = cne_r(v150, splat(4294967295u32 as u32));
									v162 = and_r(v149, v161);
									v163 = any(&v162);
									if v163 {
										v166 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v162, a0, v26, v150, v31);
										(v169, v170, v171) = (v162, v41, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v172 = any(&v169);
												if v172 {
													v184 = clt_r(v170, v70);
													v187 = and_r(v184, ceq_r(v171, R([vdupq_n_u32(0); 2])));
													v188 = and_r(v169, v187);
													v189 = any(&v188);
													if v189 {
														'b44: {
															v192 = mul_r(splat(4u32 as u32), v170);
															v193 = add_r(splat(v24 as u32), v192);
															v196 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v188, v193), 1);
															v197 = cne_r(v196, splat(1u32 as u32));
															v198 = v197;
															v199 = and_r(v188, v198);
															v200 = any(&v199);
															if v200 {
																v203 = add_r(splat(v22 as u32), v192);
																v206 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v199, v203), 1);
																v207 = ib8bcc27bbda3ea08(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v199, a0, v206, v31);
																v209 = bsl_r(v199, eq64(v207, v166), v197);
																v212 = v209;
																break 'b44;
															} else {
																v212 = v197;
																break 'b44;
															}
														}
														v213 = bsl_r(v188, v212, v171);
														v214 = bic_r(v188, v151);
														v215 = any(&v214);
														if v215 {
															v218 = bsl_r(v214, add_r(v170, splat(1u32 as u32)), v170);
															(v169, v170, v171) = (v214, v218, v213);
															continue 'l34;
														} else {
															v174 = v213;
															break 'b39;
														}
													} else {
														v174 = v171;
														break 'b39;
													}
												} else {
													v174 = v171;
													break 'b39;
												}
											}
											v175 = bic_r(v162, v151);
											v177 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
											v178 = and_r(v175, v177);
											v179 = bsl_r(v178, splat(if false { u32::MAX } else { 0 }), v152);
											v180 = orr_r(v151, v178);
											v181 = bic_r(v162, v180);
											v182 = any(&v181);
											if v182 {
												v221 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v181, v138);
												v222 = bsl_r(v181, v221, v150);
												(v149, v150, v151, v152) = (v181, v222, v180, v179);
												continue 'l27;
											} else {
												(v155, v156) = (v180, v179);
												break 'b33;
											}
										}
									} else {
										(v155, v156) = (v151, v152);
										break 'b33;
									}
								} else {
									(v155, v156) = (v151, v152);
									break 'b33;
								}
							}
							v157 = bic_r(v107, v155);
							v158 = bsl_r(v157, splat(if true { u32::MAX } else { 0 }), v156);
							v147 = v158;
							break 'b28;
						}
					} else {
						v147 = v106;
						break 'b28;
					}
				}
				return v147;
			}
		}
	}
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe fn ief3a65889b794de0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

/// `ix_entry`, called.
pub(super) unsafe fn iefa9d542df137fc0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `merge_encsum_items_n`, called.
pub(super) unsafe fn iefc4116603d2864a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25700, 104);
	v75 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v76 = fla(cx.fp as u64 + 25696, 104);
	v77 = ld_u32(((cx.fp as u64 + 25696)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(mul_r(v75, v77), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `ungiven_one`, called.
pub(super) unsafe fn iefef9b83c8602184(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<4>, a4: u32, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v72: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v98: R<2>;
	let mut v113: bool;
	let mut v109: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v124: i32;
	let mut v141: R<2>;
	'b5: {
		v4 = k;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a3)[first(&v4)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v4)] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, splat(a1 as u32), a2);
			v35 = ceq_r(v33, R([vdupq_n_u32(0); 2]));
			v36 = and_r(v4, v35);
			v37 = bic_r(v4, v36);
			v38 = any(&v37);
			if v38 {
				v45 = lda_u32(add64(a3, splat64(336u64 as u64)), v37);
				v47 = lda_u32(add64(a3, splat64(332u64 as u64)), v37);
				v49 = clt_r(v45, v47);
				v50 = bic_r(v37, v49);
				v51 = bsl_r(v50, v47, v45);
				(v54, v55, v56, v57) = (v37, splat(0u32 as u32), splat(0u32 as u32), v36);
				'l6: loop {
					'b11: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, v51);
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								'b16: {
									v72 = lda_u64(add64(a3, splat64(600u64 as u64)), v67);
									v78 = lda_u32(add64(a3, add64(v72, cat_w(mul_r(splat(4u32 as u32), v55), R([vdupq_n_u32(0); 2])))), v67);
									v79 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v78.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v80 = v79;
									v81 = and_r(v67, v80);
									v82 = any(&v81);
									if v82 {
										v85 = i865569fdf95c153a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v81, a0, a1, a2, a3, v55, a4);
										v86 = bsl_r(v81, v85, v79);
										v89 = v86;
										break 'b16;
									} else {
										v89 = v79;
										break 'b16;
									}
								}
								v90 = v89;
								v91 = and_r(v67, v90);
								v92 = bsl_r(v91, splat(0u32 as u32), v56);
								v93 = orr_r(v57, v91);
								v94 = bic_r(v67, v93);
								v95 = any(&v94);
								if v95 {
									v98 = bsl_r(v94, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v94, v98, v92, v93);
									continue 'l6;
								} else {
									(v60, v61) = (v93, v92);
									break 'b11;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b11;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b11;
						}
					}
					v62 = bic_r(v37, v60);
					v63 = any(&v62);
					if v63 {
						'b22: {
							v102 = ne64(a5, splat64(0u64 as u64));
							v103 = and_r(v62, v102);
							v104 = any(&v103);
							if v104 {
								(v111, v112) = (v103, splat(0u32 as u32));
								'l21: loop {
									'b27: {
										v113 = any(&v111);
										if v113 {
											v129 = clt_r(v112, splat(a4 as u32));
											v130 = and_r(v111, v129);
											v131 = any(&v130);
											if v131 {
												v134 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v130, a0, splat(a1 as u32), a2, v112);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v130, a5, a6, v112, v134);
												v136 = bic_r(v130, v60);
												v137 = any(&v136);
												if v137 {
													v141 = bsl_r(v136, add_r(v112, splat(1u32 as u32)), v112);
													(v111, v112) = (v136, v141);
													continue 'l21;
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
									v115 = bic_r(v103, v60);
									v116 = ((-1i64 as i32) as u32);
									v118 = lda_u64(add64(a5, splat64(600u64 as u64)), v115);
									v123 = add64(a5, add64(v118, cat_w(mul_r(splat(4u32 as u32), a6), R([vdupq_n_u32(0); 2]))));
									v124 = (v116 as i32);
									sta_u32(v123, v115, splat(v124 as u32));
									i148855b411981120(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v115, a5, a6, splat(v124 as u32));
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
						v109 = bsl_r(v62, splat(1u32 as u32), v61);
						v42 = v109;
						break 'b5;
					} else {
						v42 = v61;
						break 'b5;
					}
				}
			} else {
				v42 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v40 = i522696d535360bd8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2, v21, a4, v26, a6);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `wv_wave`, called.
pub(super) unsafe fn if044ac8f2b96b7b8(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `seq_line`, called.
pub(super) unsafe fn if044ffe7b7597a8a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla(cx.fp as u64 + 4096, 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla(cx.fp as u64 + 4100, 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64 + 4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla(cx.fp as u64 + 4104, 32);
		{ let i = words2(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64 + 4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla(cx.fp as u64 + 4108, 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64 + 4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 4112, 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		{ let i = words2(iota(0)); stj_u32(v2, v64, |j| (((cx.fp as u64 + 4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla(cx.fp as u64 + 4116, 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64 + 4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla(cx.fp as u64 + 4120, 32);
	v79 = ld_u32(((cx.fp as u64 + 4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla(cx.fp as u64 + 4124, 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64 + 4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 4096), iota(0), 32), &v2, 32);
	return ;
}

/// `wave_head_count_items_inner`, called.
pub(super) unsafe fn if0d7a0cc913a2a7c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_head`, called.
pub(super) unsafe fn if0ea3b71e3914ba4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wave_filter_count_items_inner`, called.
pub(super) unsafe fn if1048accfa5933ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal`'s chunk of every lane.
pub(super) unsafe fn if12c4b020c3bcd7f(cx: Cx) {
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
	ib27e772941272f3d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_words`, called.
pub(super) unsafe fn if18f36b27381e4bd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v26: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v9 = fla(cx.fp as u64 + 6656, 368);
	v10 = fla(cx.fp as u64 + 18432, 368);
	i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v12 = fla(cx.fp as u64 + 60416, 368);
	cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
	cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v0, 368);
	v15 = fla(cx.fp as u64 + 6960, 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6832, 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6956, 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v22, v23) = (v0, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v22);
			if v24 {
				v30 = clt_r(v23, a4);
				v31 = and_r(v22, v30);
				v32 = any(&v31);
				if v32 {
					v35 = fla(cx.fp as u64 + 6936, 368);
					v36 = cat_w(v23, R([vdupq_n_u32(0); 2]));
					v39 = shlv64(v36, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v23), R([vdupq_n_u32(0); 2]))), splat(63)));
					v40 = ld_u64(((cx.fp as u64 + 6936)) as *const u8, iota(0), 368);
					{ let i = words2(iota(0)); stj_u64(v31, orr_r(v40, v39), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v32 {
						v46 = bsl_r(v31, add_r(v23, splat(1u32 as u32)), v23);
						(v22, v23) = (v31, v46);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v26 = fla(cx.fp as u64 + 30720, 368);
		cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6656), iota(0), 368), &v0, 368);
		return ;
	}
}

/// `po_search`, called.
pub(super) unsafe fn if198ebef74204306(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v19: bool;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v123: bool;
	let mut v94: R<2>;
	let mut v96: R<4>;
	let mut v100: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v104: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v203: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v215: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v531: R<4>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v233: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v235: R<2>;
	let mut v523: R<2>;
	let mut v546: bool;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v551: R<2>;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v548: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v280: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v282: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v576: bool;
	let mut v274: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v581: R<2>;
	let mut v583: R<4>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v578: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v316: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v600: u32;
	let mut v601: R<2>;
	let mut v608: R<4>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v351: bool;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v342: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v620: u64;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v628: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v632: u32;
	let mut v633: R<2>;
	let mut v635: R<4>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v644: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v519: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v425: R<4>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v468: R<4>;
	let mut v470: R<4>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v490: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v501: R<4>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v510: R<2>;
	let mut v512: R<4>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	v33 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	(v37, v38, v39, v40, v41) = (v6, splat(0u32 as u32), v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v42 = any(&v37);
			if v42 {
				v51 = clt_r(v38, splat(v33 as u32));
				v52 = and_r(v37, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v59 = ne64(and_r(shrv64(a2, and_r(lo::<2, 4>(cat_w(v38, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v60 = v59;
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							v65 = i9549c5b016c23232(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v61, a0, a1, v38);
							v67 = bsl_r(v61, ceq_r(v65, R([vdupq_n_u32(0); 2])), v59);
							v70 = v67;
							break 'b11;
						} else {
							v70 = v59;
							break 'b11;
						}
					}
					'b20: {
						v71 = v70;
						v72 = and_r(v52, v71);
						v73 = bic_r(v52, v72);
						v74 = bic_r(v73, v39);
						v75 = any(&v74);
						if v75 {
							v78 = ceq_r(v40, splat(12u32 as u32));
							v79 = and_r(v74, v78);
							v80 = bsl_r(v79, splat(if false { u32::MAX } else { 0 }), v41);
							v81 = orr_r(v39, v79);
							v82 = bic_r(v74, v72);
							v83 = bic_r(v82, v81);
							v84 = any(&v83);
							if v84 {
								v94 = add_r(add_r(a4, splat(114688u32 as u32)), v40);
								v96 = add64(splat64(a3 as u64), cat_w(v94, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v94); stj_u8(v83, and_r(v38, splat(0xff)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v100 = bsl_r(v83, add_r(v40, splat(1u32 as u32)), v40);
								(v87, v88, v89) = (v81, v100, v80);
								break 'b20;
							} else {
								(v87, v88, v89) = (v81, v40, v80);
								break 'b20;
							}
						} else {
							(v87, v88, v89) = (v39, v40, v41);
							break 'b20;
						}
					}
					v90 = bic_r(v52, v87);
					v91 = any(&v90);
					if v91 {
						v104 = bsl_r(v90, add_r(v38, splat(1u32 as u32)), v38);
						(v37, v38, v39, v40, v41) = (v90, v104, v87, v88, v89);
						continue 'l1;
					} else {
						(v44, v45, v46) = (v87, v88, v89);
						break 'b6;
					}
				} else {
					(v44, v45, v46) = (v39, v40, v41);
					break 'b6;
				}
			} else {
				(v44, v45, v46) = (v39, v40, v41);
				break 'b6;
			}
		}
		'b14: {
			v47 = bic_r(v6, v44);
			v48 = any(&v47);
			if v48 {
				v108 = clt_r(v45, splat(2u32 as u32));
				v109 = and_r(v47, v108);
				v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v46);
				v111 = orr_r(v44, v109);
				v112 = bic_r(v47, v111);
				v113 = any(&v112);
				if v113 {
					v118 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v45.0[r], vdupq_n_u32(31))))));
					(v121, v122) = (v112, splat(0u32 as u32));
					'l17: loop {
						'b27: {
							v123 = any(&v121);
							if v123 {
								v141 = clt_r(v122, v118);
								v142 = and_r(v121, v141);
								v143 = any(&v142);
								if v143 {
									v147 = add_r(a4, mul_r(splat(24u32 as u32), v122));
									{ let i = words2(v147); stj_u64(v142, splat64(18446744073709551615u64 as u64), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v151 = bic_r(v142, v111);
									v152 = any(&v151);
									if v152 {
										v156 = bsl_r(v151, add_r(v122, splat(1u32 as u32)), v122);
										(v121, v122) = (v151, v156);
										continue 'l17;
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
						v125 = fla(cx.fp as u64 + 10496, 8);
						{ let i = words2(iota(0)); stj_u64(v112, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v127 = fla(cx.fp as u64 + 10752, 8);
						{ let i = words2(iota(0)); stj_u64(v112, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v129 = fla(cx.fp as u64 + 11008, 8);
						{ let i = words2(iota(0)); stj_u64(v112, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v131 = ifd60159c877e86e4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v112, splat64(a0 as u64), splat64(a1 as u64), v125, v127, v129);
						v133 = ceq_r(v131, R([vdupq_n_u32(0); 2]));
						v134 = and_r(v112, v133);
						v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v110);
						v136 = orr_r(v111, v134);
						v137 = bic_r(v112, v136);
						v138 = any(&v137);
						if v138 {
							v159 = ld64n((cx.fp as u64 + 10496) as u64);
							v160 = i47c8f41032c3c4e3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v137, a3, a4, v45, v159);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(splat64(a3 as u64), cat_w(v162, R([vdupq_n_u32(0); 2])));
							v165 = ld64n((cx.fp as u64 + 10752) as u64);
							{ let i = words2(v162); stj_u64(v137, v165, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v167 = add_r(v162, splat(8u32 as u32));
							v169 = add64(splat64(a3 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
							v170 = ld64n((cx.fp as u64 + 11008) as u64);
							{ let i = words2(v167); stj_u64(v137, v170, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v172 = add_r(v162, splat(16u32 as u32));
							v174 = add64(splat64(a3 as u64), cat_w(v172, R([vdupq_n_u32(0); 2])));
							v175 = ld64n((cx.fp as u64 + 10496) as u64);
							{ let i = words2(v172); stj_u64(v137, v175, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v177 = add_r(a4, splat(98304u32 as u32));
							v179 = add_r(v177, mul_r(splat(4u32 as u32), v160));
							{ let i = words2(v179); stj_u32(v137, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v185, v186, v187, v188) = (v137, v160, v136, v135);
							'l32: loop {
								'b37: {
									v189 = any(&v185);
									if v189 {
										v197 = clt_r(v186, v118);
										v198 = and_r(v185, v197);
										v199 = any(&v198);
										if v199 {
											'b43: {
												v203 = add_r(a4, mul_r(splat(24u32 as u32), v186));
												v206 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v198, v203), 1);
												v208 = eq64(v206, splat64(18446744073709551615u64 as u64));
												v209 = and_r(v198, v208);
												v210 = bic_r(v198, v209);
												v211 = bic_r(v210, v187);
												v212 = any(&v211);
												if v212 {
													v215 = add_r(v203, splat(8u32 as u32));
													v218 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v215), 1);
													v219 = add_r(v203, splat(16u32 as u32));
													v222 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v211, v219), 1);
													(v230, v231, v232) = (v211, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v233 = any(&v230);
															if v233 {
																v238 = clt_r(v231, v45);
																v239 = and_r(v230, v238);
																v240 = any(&v239);
																if v240 {
																	'b62: {
																		v244 = add_r(add_r(a4, splat(114688u32 as u32)), v231);
																		v247 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v239, v244), 1);
																		v248 = v247;
																		v251 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v231.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v256 = and_r(v251, eq64(and_r(shrv64(v222, and_r(lo::<2, 4>(cat_w(v247, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v257 = v256;
																		v258 = and_r(v239, v257);
																		v259 = any(&v258);
																		if v259 {
																			v262 = i3b472939e6df5325(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v258, a0, a1, v248, v222);
																			v263 = bsl_r(v258, v262, v256);
																			v266 = v263;
																			break 'b62;
																		} else {
																			v266 = v256;
																			break 'b62;
																		}
																	}
																	v267 = v266;
																	v268 = and_r(v239, v267);
																	v269 = bsl_r(v268, splat(if true { u32::MAX } else { 0 }), v232);
																	v270 = bic_r(v239, v187);
																	v271 = any(&v270);
																	if v271 {
																		v274 = bsl_r(v270, add_r(v231, splat(1u32 as u32)), v231);
																		(v230, v231, v232) = (v270, v274, v269);
																		continue 'l42;
																	} else {
																		v235 = v269;
																		break 'b53;
																	}
																} else {
																	v235 = v232;
																	break 'b53;
																}
															} else {
																v235 = v232;
																break 'b53;
															}
														}
														(v277, v278, v279) = (v211, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v280 = any(&v277);
																if v280 {
																	v285 = clt_r(v278, v45);
																	v286 = and_r(v277, v285);
																	v287 = any(&v286);
																	if v287 {
																		'b84: {
																			v291 = add_r(add_r(a4, splat(114688u32 as u32)), v278);
																			v294 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v286, v291), 1);
																			v295 = v294;
																			v298 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v278.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v304 = orr_r(v298, ne64(and_r(shrv64(v222, and_r(lo::<2, 4>(cat_w(v294, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v305 = and_r(v286, v304);
																			v306 = bic_r(v286, v305);
																			v307 = bic_r(v306, v187);
																			v308 = any(&v307);
																			if v308 {
																				'b90: {
																					v311 = v235;
																					v312 = and_r(v307, v311);
																					v313 = any(&v312);
																					if v313 {
																						v320 = i3b472939e6df5325(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v312, a0, a1, v295, v222);
																						v322 = bsl_r(v312, ceq_r(v320, R([vdupq_n_u32(0); 2])), v235);
																						v325 = v322;
																						break 'b90;
																					} else {
																						v325 = v235;
																						break 'b90;
																					}
																				}
																				v326 = v325;
																				v327 = and_r(v307, v326);
																				v328 = orr_r(v305, v327);
																				v329 = bic_r(v307, v328);
																				v330 = bic_r(v329, v187);
																				v331 = any(&v330);
																				if v331 {
																					v333 = fla(cx.fp as u64 + 13824, 4);
																					v334 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v330, splat64(a0 as u64), splat64(a1 as u64), v295, v222, v333);
																					v336 = cne_r(v334, splat(0u32 as u32));
																					v337 = and_r(v330, v336);
																					v338 = bsl_r(v337, splat(if true { u32::MAX } else { 0 }), v279);
																					v316 = v338;
																					break 'b84;
																				} else {
																					v316 = v279;
																					break 'b84;
																				}
																			} else {
																				v316 = v279;
																				break 'b84;
																			}
																		}
																		v317 = bic_r(v286, v187);
																		v318 = any(&v317);
																		if v318 {
																			v342 = bsl_r(v317, add_r(v278, splat(1u32 as u32)), v278);
																			(v277, v278, v279) = (v317, v342, v316);
																			continue 'l58;
																		} else {
																			v282 = v316;
																			break 'b72;
																		}
																	} else {
																		v282 = v279;
																		break 'b72;
																	}
																} else {
																	v282 = v279;
																	break 'b72;
																}
															}
															if v212 {
																(v347, v348, v349, v350) = (v211, splat(0u32 as u32), v187, v188);
																'l85: loop {
																	v351 = any(&v347);
																	if v351 {
																		v354 = clt_r(v348, v45);
																		v355 = and_r(v347, v354);
																		v356 = any(&v355);
																		if v356 {
																			'b108: {
																				v360 = add_r(add_r(a4, splat(114688u32 as u32)), v348);
																				v363 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v355, v360), 1);
																				v364 = v363;
																				v367 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v348.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v368 = cat_w(v363, R([vdupq_n_u32(0); 2]));
																				v373 = orr_r(v367, ne64(and_r(shrv64(v222, and_r(lo::<2, 4>(v368), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v374 = and_r(v355, v373);
																				v375 = bic_r(v355, v374);
																				v376 = bic_r(v375, v349);
																				v377 = any(&v376);
																				if v377 {
																					'b111: {
																						v380 = v235;
																						v381 = and_r(v376, v380);
																						v382 = any(&v381);
																						if v382 {
																							v390 = i3b472939e6df5325(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v381, a0, a1, v364, v222);
																							v392 = bsl_r(v381, ceq_r(v390, R([vdupq_n_u32(0); 2])), v235);
																							v395 = v392;
																							break 'b111;
																						} else {
																							v395 = v235;
																							break 'b111;
																						}
																					}
																					v396 = v395;
																					v397 = and_r(v376, v396);
																					v398 = orr_r(v374, v397);
																					v399 = bic_r(v376, v398);
																					v400 = bic_r(v399, v349);
																					v401 = any(&v400);
																					if v401 {
																						'b122: {
																							v403 = v282;
																							v404 = and_r(v400, v403);
																							v405 = any(&v404);
																							if v405 {
																								v408 = fla(cx.fp as u64 + 13824, 4);
																								v409 = i6ea28b78a8b16717(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v404, splat64(a0 as u64), splat64(a1 as u64), v364, v222, v408);
																								v411 = bsl_r(v404, ceq_r(v409, splat(0u32 as u32)), v282);
																								v414 = v411;
																								break 'b122;
																							} else {
																								v414 = v282;
																								break 'b122;
																							}
																						}
																						v415 = v414;
																						v416 = and_r(v400, v415);
																						v417 = orr_r(v398, v416);
																						v418 = bic_r(v400, v417);
																						v419 = bic_r(v418, v349);
																						v420 = any(&v419);
																						if v420 {
																							v422 = fla(cx.fp as u64 + 14080, 48);
																							v423 = fla(cx.fp as u64 + 15616, 48);
																							id375af1f09d98c0c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v419, a0, a1, v364, v222);
																							v425 = fla(cx.fp as u64 + 33280, 48);
																							cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v419, 48);
																							cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v419, 48);
																							v428 = fla(cx.fp as u64 + 14124, 48);
																							v429 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																							v431 = ceq_r(v429, splat(0u32 as u32));
																							v432 = and_r(v419, v431);
																							v433 = bsl_r(v432, splat(if false { u32::MAX } else { 0 }), v350);
																							v434 = orr_r(v349, v432);
																							v435 = bic_r(v419, v417);
																							v436 = bic_r(v435, v434);
																							v437 = any(&v436);
																							if v437 {
																								'b129: {
																									v440 = fla(cx.fp as u64 + 17152, 8);
																									v441 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v436, v422, v206, v218);
																									{ let i = words2(iota(0)); stj_u64(v436, v441, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v443 = fla(cx.fp as u64 + 17408, 8);
																									v444 = fla(cx.fp as u64 + 14088, 48);
																									v445 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																									v446 = ge64(splat64(4294967295u64 as u64), v218);
																									v449 = and_r(v446, ge64(splat64(4294967295u64 as u64), v445));
																									v450 = and_r(v436, v449);
																									v452 = shr64(mul64(v218, v445), (16u64 as u32) % 64);
																									v453 = bic_r(v436, v417);
																									v454 = bic_r(v453, v450);
																									v455 = any(&v454);
																									if v455 {
																										v459 = ge64(v218, v445);
																										v460 = bic_r(v454, v459);
																										v461 = bsl_w(v460, v445, v218);
																										v462 = bsl_w(v460, v218, v445);
																										v464 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v454, shr64(v461, (16u64 as u32) % 64), v462);
																										v465 = bsl_w(v454, v464, v452);
																										v468 = v465;
																										break 'b129;
																									} else {
																										v468 = v452;
																										break 'b129;
																									}
																								}
																								{ let i = words2(iota(0)); stj_u64(v436, v468, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v470 = fla(cx.fp as u64 + 17664, 8);
																								{ let i = words2(iota(0)); stj_u64(v436, orr_r(v222, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v368), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v474 = ifd60159c877e86e4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v436, splat64(a0 as u64), splat64(a1 as u64), v470, v440, v443);
																								v476 = ceq_r(v474, R([vdupq_n_u32(0); 2]));
																								v477 = and_r(v436, v476);
																								v478 = bsl_r(v477, splat(if false { u32::MAX } else { 0 }), v433);
																								v479 = orr_r(v434, v477);
																								v480 = bic_r(v453, v479);
																								v481 = any(&v480);
																								if v481 {
																									v483 = ld64n((cx.fp as u64 + 17664) as u64);
																									v484 = ia5cf563d24eb2cf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v480, splat64(a3 as u64), a4, v45, v483);
																									v486 = add_r(a4, mul_r(splat(24u32 as u32), v484));
																									v487 = ld64n((cx.fp as u64 + 17152) as u64);
																									v489 = add64(splat64(a3 as u64), cat_w(v486, R([vdupq_n_u32(0); 2])));
																									v490 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v480, v486), 1);
																									v492 = lt64(v487, v490);
																									v493 = and_r(v480, v492);
																									v494 = any(&v493);
																									if v494 {
																										v497 = ld64n((cx.fp as u64 + 17152) as u64);
																										{ let i = words2(v486); stj_u64(v493, v497, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v499 = add_r(v486, splat(8u32 as u32));
																										v501 = add64(splat64(a3 as u64), cat_w(v499, R([vdupq_n_u32(0); 2])));
																										v502 = ld64n((cx.fp as u64 + 17408) as u64);
																										{ let i = words2(v499); stj_u64(v493, v502, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v504 = add_r(v486, splat(16u32 as u32));
																										v506 = add64(splat64(a3 as u64), cat_w(v504, R([vdupq_n_u32(0); 2])));
																										v507 = ld64n((cx.fp as u64 + 17664) as u64);
																										{ let i = words2(v504); stj_u64(v493, v507, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v510 = add_r(v177, mul_r(splat(4u32 as u32), v484));
																										v512 = add64(splat64(a3 as u64), cat_w(v510, R([vdupq_n_u32(0); 2])));
																										{ let i = words2(v510); stj_u32(v493, orr_r(v186, R(core::array::from_fn(|r| vshlq_u32(v348.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v385, v386) = (v479, v478);
																										break 'b108;
																									} else {
																										(v385, v386) = (v479, v478);
																										break 'b108;
																									}
																								} else {
																									(v385, v386) = (v479, v478);
																									break 'b108;
																								}
																							} else {
																								(v385, v386) = (v434, v433);
																								break 'b108;
																							}
																						} else {
																							(v385, v386) = (v349, v350);
																							break 'b108;
																						}
																					} else {
																						(v385, v386) = (v349, v350);
																						break 'b108;
																					}
																				} else {
																					(v385, v386) = (v349, v350);
																					break 'b108;
																				}
																			}
																			v387 = bic_r(v355, v385);
																			v388 = any(&v387);
																			if v388 {
																				v519 = bsl_r(v387, add_r(v348, splat(1u32 as u32)), v348);
																				(v347, v348, v349, v350) = (v387, v519, v385, v386);
																				continue 'l85;
																			} else {
																				(v225, v226) = (v385, v386);
																				break 'b43;
																			}
																		} else {
																			(v225, v226) = (v349, v350);
																			break 'b43;
																		}
																	} else {
																		(v225, v226) = (v349, v350);
																		break 'b43;
																	}
																}
															} else {
																(v225, v226) = (v187, v188);
																break 'b43;
															}
														}
													}
												} else {
													(v225, v226) = (v187, v188);
													break 'b43;
												}
											}
											v227 = bic_r(v198, v225);
											v228 = any(&v227);
											if v228 {
												v523 = bsl_r(v227, add_r(v186, splat(1u32 as u32)), v186);
												(v185, v186, v187, v188) = (v227, v523, v225, v226);
												continue 'l32;
											} else {
												(v191, v192) = (v225, v226);
												break 'b37;
											}
										} else {
											(v191, v192) = (v187, v188);
											break 'b37;
										}
									} else {
										(v191, v192) = (v187, v188);
										break 'b37;
									}
								}
								v193 = bic_r(v137, v191);
								v194 = any(&v193);
								if v194 {
									v526 = sub_r(v118, splat(1u32 as u32));
									v528 = add_r(a4, mul_r(splat(24u32 as u32), v526));
									v531 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v193, v528), 1);
									v533 = eq64(v531, splat64(18446744073709551615u64 as u64));
									v534 = and_r(v193, v533);
									v535 = bsl_r(v534, splat(if false { u32::MAX } else { 0 }), v192);
									v536 = orr_r(v191, v534);
									v537 = bic_r(v193, v536);
									v538 = any(&v537);
									if v538 {
										(v543, v544, v545) = (v537, v526, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v546 = any(&v543);
												if v546 {
													v551 = add_r(v177, mul_r(splat(4u32 as u32), v544));
													v553 = add64(splat64(a3 as u64), cat_w(v551, R([vdupq_n_u32(0); 2])));
													v554 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v543, v551), 1);
													v556 = cne_r(v554, splat(4294967295u32 as u32));
													v557 = and_r(v543, v556);
													v558 = any(&v557);
													if v558 {
														v562 = bsl_r(v557, add_r(v545, splat(1u32 as u32)), v545);
														v563 = bic_r(v557, v536);
														v564 = any(&v563);
														if v564 {
															v567 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v563, v551), 1);
															v569 = bsl_r(v563, and_r(v567, splat(65535u32 as u32)), v544);
															(v543, v544, v545) = (v563, v569, v562);
															continue 'l50;
														} else {
															v548 = v562;
															break 'b61;
														}
													} else {
														v548 = v545;
														break 'b61;
													}
												} else {
													v548 = v545;
													break 'b61;
												}
											}
											(v572, v573, v574, v575) = (v537, v526, v548, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v576 = any(&v572);
													if v576 {
														v581 = add_r(v177, mul_r(splat(4u32 as u32), v573));
														v583 = add64(splat64(a3 as u64), cat_w(v581, R([vdupq_n_u32(0); 2])));
														v584 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v572, v581), 1);
														v586 = cne_r(v584, splat(4294967295u32 as u32));
														v587 = and_r(v572, v586);
														v588 = any(&v587);
														if v588 {
															v591 = add_r(a4, splat(114688u32 as u32));
															v592 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v587, v581), 1);
															v594 = add_r(v591, R(core::array::from_fn(|r| vshlq_u32(v592.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
															v597 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v587, v594), 1);
															v599 = bsl_r(v587, sub_r(v574, splat(1u32 as u32)), v574);
															v600 = v35.wrapping_add(24u32);
															v601 = add_r(splat(v600 as u32), v599);
															{ let i = words2(v601); stj_u8(v587, v597, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v608 = bsl_w(v587, orr_r(v575, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v597, R([vdupq_n_u32(0); 2]))), splat(63)))), v575);
															v609 = bic_r(v587, v536);
															v610 = any(&v609);
															if v610 {
																v613 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v609, v581), 1);
																v615 = bsl_r(v609, and_r(v613, splat(65535u32 as u32)), v573);
																(v572, v573, v574, v575) = (v609, v615, v599, v608);
																continue 'l67;
															} else {
																v578 = v608;
																break 'b81;
															}
														} else {
															v578 = v575;
															break 'b81;
														}
													} else {
														v578 = v575;
														break 'b81;
													}
												}
												'b96: {
													if v538 {
														(v618, v619) = (0u32, v548);
														'l95: loop {
															'b105: {
																v620 = (v618 as u64);
																v624 = eq64(and_r(shr64(v578, (v620 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v625 = and_r(v537, v624);
																v626 = any(&v625);
																if v626 {
																	v632 = v35.wrapping_add(24u32);
																	v633 = add_r(splat(v632 as u32), v619);
																	v635 = add64(splat64(a5 as u64), cat_w(v633, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v633); stj_u8(v625, splat(((v618 as u8)) as u32), |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v639 = bsl_r(v625, add_r(v619, splat(1u32 as u32)), v619);
																	v642 = v639;
																	break 'b105;
																} else {
																	v642 = v619;
																	break 'b105;
																}
															}
															if v538 {
																v644 = v618.wrapping_add(1u32);
																if v538 {
																	if ((v644 < 64u32)) {
																		(v618, v619) = (v644, v642);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v628 = bsl_r(v537, splat(if true { u32::MAX } else { 0 }), v535);
												v116 = v628;
												break 'b14;
											}
										}
									} else {
										v116 = v535;
										break 'b14;
									}
								} else {
									v116 = v192;
									break 'b14;
								}
							}
						} else {
							v116 = v135;
							break 'b14;
						}
					}
				} else {
					v116 = v110;
					break 'b14;
				}
			} else {
				v116 = v46;
				break 'b14;
			}
		}
		return v116;
	}
}

