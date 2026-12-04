//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_ixopen`, called.
pub(super) unsafe fn i259075a1c004e43e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v94: R<2>;
	let mut v97: u64;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v182: u16;
	let mut v183: u32;
	let mut v184: u64;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v264: R<2>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: u32;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v26 = (cx.fp as u64 + 256);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v26 as u64) as *mut u8, 472); }
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = (((v26 as u64)) as *const u32).read_unaligned();
			v39 = clt_r(v30, splat(v37 as u32));
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = i984d3f8cf8df5747(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v40, splat64(a0 as u64), splat64(v26 as u64), v30);
				v45 = v26.wrapping_add(16u64);
				v46 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v40, v30), 4);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words2(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 2])));
								v80 = v26.wrapping_add(56u64);
								v82 = add64(splat64(v80 as u64), mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = (cx.fp as u64 + 260);
						v62 = (((base_on(&v60, (v61 as u64)) as u64)) as *const u32).read_unaligned();
						v64 = cge_r(v30, splat(v62 as u32));
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v97 = v26.wrapping_add(36u64);
								v99 = ld_u32((0u64.wrapping_add((v97 as u64))) as *const u8, ix_on(v65, v30), 4);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = (cx.fp as u64 + 476);
									v117 = (((v116 as u64)) as *const u32).read_unaligned();
									v121 = bsl_r(v103, splat(v117.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0) as u32), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = (cx.fp as u64 + 476);
							v132 = (((base_on(&v129, (v131 as u64)) as u64)) as *const u32).read_unaligned();
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, splat(v132 as u32), v33));
							v135 = (((v131 as u64)) as *const u32).read_unaligned();
							v137 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, splat(4u32.wrapping_mul(v135) as u32), splat(8u32 as u32));
							v139 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), splat(8u32 as u32));
							v140 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, v134, splat(8u32 as u32));
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words2(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, v156, v137, splat(v157 as u32), 4u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = (cx.fp as u64 + 472);
								v169 = (((base_on(&v167, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v173 = (((base_on(&v167, (a0.wrapping_add(((v169.wrapping_add(32u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v175 = and_r(v165, splat(if ((v173 == 1u32)) { u32::MAX } else { 0 }));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = (((base_on(&v177, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v182 = (((base_on(&v177, (a0.wrapping_add(((v178 as u64))).wrapping_add(16u64) as u64)) as u64)) as *const u16).read_unaligned();
								v183 = (v182 as u32);
								v184 = v26.wrapping_add(56u64);
								v188 = ld_u32(base_on(&v177, 0u64.wrapping_add((v184 as u64)).wrapping_add(0u64)), ix_on(v177, v30), 32);
								v191 = and_r(v175, ceq_r(splat(v183 as u32), v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words2(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								'b34: {
									v213 = (cx.fp as u64 + 484);
									v214 = (((v213 as u64)) as *const u32).read_unaligned();
									v217 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, splat(4u32.wrapping_mul(v214.wrapping_add(1u32)) as u32), splat(8u32 as u32));
									v218 = (cx.fp as u64 + 476);
									v219 = (((v218 as u64)) as *const u32).read_unaligned();
									if ((v219 > 1u32)) {
										v223 = (((v218 as u64)) as *const u32).read_unaligned();
										v224 = bsl_r(v210, splat(v223 as u32), v34);
										v228 = v224;
										break 'b34;
									} else {
										v226 = bsl_r(v210, splat(1u32 as u32), v34);
										v228 = v226;
										break 'b34;
									}
								}
								v230 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v228), splat(8u32 as u32));
								v231 = ceq_r(v217, splat(4294967295u32 as u32));
								v234 = orr_r(v231, ceq_r(v230, splat(4294967295u32 as u32)));
								v235 = and_r(v210, v234);
								v236 = orr_r(v109, v235);
								v237 = bic_r(v210, v208);
								v238 = bic_r(v237, v236);
								v239 = any(&v238);
								if v239 {
									v241 = add_r(v44, splat(24u32 as u32));
									v243 = add64(splat64(a0 as u64), cat_w(v241, R([vdupq_n_u32(0); 2])));
									v244 = (((v213 as u64)) as *const u32).read_unaligned();
									{ let i = words2(v241); stj_u64(v238, splat64(((v244.wrapping_sub(1u32) as u64)) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v248 = add_r(v44, splat(32u32 as u32));
									v249 = (((v213 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v248, v217, splat(v249.wrapping_add(1u32) as u32), 4u32);
									v252 = add_r(v44, splat(40u32 as u32));
									v253 = (((v218 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v252, v230, splat(v253 as u32), 4u32);
									v255 = add_r(v44, splat(48u32 as u32));
									v256 = (((v218 as u64)) as *const u32).read_unaligned();
									v258 = add_r(v230, splat(4u32.wrapping_mul(v256) as u32));
									v259 = (((v218 as u64)) as *const u32).read_unaligned();
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v255, v258, splat(v259 as u32), 4u32);
									(v196, v197) = (v236, v228);
									break 'b26;
								} else {
									(v196, v197) = (v236, v228);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v264 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v264, v196, v110, v111, v197);
						continue 'l1;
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
	}
}

/// `wv_owner`, called.
pub(super) unsafe fn i2598ec7b571f82f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `enc_put`, called.
pub(super) unsafe fn i259d1c60e869c820(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, splat(v88 as u32), splat(0u32 as u32), splat(0u32 as u32), 8u32);
		v90 = a2.wrapping_add(56u32);
		i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, splat(v90 as u32), splat(0u32 as u32), splat(0u32 as u32), 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, splat(8u32.wrapping_mul(v95.wrapping_add(v96)) as u32), splat(8u32 as u32));
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, splat(v88 as u32), v99, splat(v95 as u32), 8u32);
				i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, splat(v90 as u32), add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), splat(v96 as u32), 8u32);
						i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `house_probe_items_inner`, called.
pub(super) unsafe fn i25c32a9291007f53(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_pscan_items`'s chunk of every lane.
pub(super) unsafe fn i25c5ce66b704d5ff(cx: Cx) {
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
	i685053b704759d45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_scan_items_inner`, called.
pub(super) unsafe fn i2601f922a966527d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i84f9d385ee00094c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `docs_of_docs_of_items_inner`, called.
pub(super) unsafe fn i263159dd128dbf71(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ord_place_pass`, called.
pub(super) unsafe fn i2651683d682407fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<2>) {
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
	v29 = i47a0b3a1363135b1(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i265f997f70e6a56f(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(v13, v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v13)))), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v13.0[r], vdupq_n_u32(31))))))), v17);
					if v30 {
						v55 = bsl_r(v29, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v29, v55, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `runs_first`, called.
pub(super) unsafe fn i2671011fa54bac19(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `enc_open`, called.
pub(super) unsafe fn i2672fafca6d975b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v78: R<2>;
	let mut v90: bool;
	let mut v233: R<2>;
	let mut v245: bool;
	let mut v85: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v240: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v107: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v253: R<2>;
	let mut v265: bool;
	let mut v114: R<2>;
	let mut v121: bool;
	let mut v260: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v275: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v282: R<2>;
	let mut v287: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v152: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v182: R<2>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v304: R<4>;
	let mut v306: u64;
	let mut v307: R<4>;
	let mut v311: u8;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v178: R<2>;
	let mut v320: u32;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v332: R<2>;
	let mut v340: R<2>;
	let mut v360: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, splat(16u32 as u32), splat(4u32 as u32));
			v56 = 24u32.wrapping_mul(v36);
			v57 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, splat(v56 as u32), splat(4u32 as u32));
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words2(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words2(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words2(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words2(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, splat(v136 as u32), splat(8u32 as u32));
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words2(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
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
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words2(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words2(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, splat(v43 as u32), 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, splat(v31 as u32), 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8192, 216);
			i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = fla(cx.fp as u64 + 32768, 216);
			cpy(at((cx.fp as u64 + 8192), iota(0), 216), at((cx.fp as u64 + 32768), iota(0), 216), &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, splat(112u32 as u32), splat(8u32 as u32));
			v202 = 136u32.wrapping_mul(v36);
			v203 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, splat(v202 as u32), splat(8u32 as u32));
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, splat(8u32 as u32));
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words2(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words2(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words2(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words2(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words2(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words2(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
											v353 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words2(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words2(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, splat(v31 as u32), 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i267b7ba2e63bfa08(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<2, 4>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<2, 4>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = ia143afbf9639e8d9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `seq_b`, called.
pub(super) unsafe fn i269698b193afce7e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	v0 = k;
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 3840, 32);
	v30 = ceq_r(a2, splat(0u32 as u32));
	v31 = bic_r(v0, v30);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v31, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v42 = fla(cx.fp as u64 + 3860, 32);
	v50 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v50), 1);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v53, a2), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 3864, 32);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `merge_count_items`'s chunk of every lane.
pub(super) unsafe fn i26ae26b070297396(cx: Cx) {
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
	i5fa5a99a1b5294c6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_group`, called.
pub(super) unsafe fn i26df07c3fba1f1ee(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `wv_of_stratum`, called.
pub(super) unsafe fn i26f779de2a59e232(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(328u64 as u64)), v2);
			v22 = ceq_r(v21, splat(4294967295u32 as u32));
			v23 = v22;
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v32 = lda_u32(add64(a0, splat64(488u64 as u64)), v24);
				v37 = lda_u32(add64(a0, cat_w(add_r(v32, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v24);
				v41 = lda_u32(add64(a0, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v43 = bsl_r(v24, ceq_r(v41, v21), v22);
				v29 = v43;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i3df1593e670bf6fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `enc_join`, called.
pub(super) unsafe fn i270da9076209cd4f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v30: i64;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: i64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v70: u64;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v96: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v200: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v213: R<4>;
	let mut v217: u64;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v273: R<4>;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v275: R<4>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v234: R<4>;
	let mut v238: u64;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v291: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v263: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v353: R<4>;
	let mut v354: R<4>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v266: R<2>;
	v4 = k;
	v15 = 0u32;
	v30 = 0i64;
	v34 = (l64(a0)[first(&v4)] as u64);
	v36 = eq64(a0, splat64(v34 as u64));
	v37 = bic_r(v4, v36);
	v38 = (l64(a1)[first(&v4)] as u64);
	v40 = eq64(a1, splat64(v38 as u64));
	v41 = bic_r(v4, v40);
	v42 = orr_r(v37, v41);
	v43 = any(&v42);
	if v43 {
		v46 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
		v47 = fla(cx.fp as u64 + 12800, 88);
		{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v49 = fla(cx.fp as u64 + 12808, 88);
		v50 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words2(iota(0)); stj_u64(v4, splat64(v50 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 12816, 88);
		v53 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words2(iota(0)); stj_u64(v4, v53, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v55 = add64(v47, splat64(40u64 as u64));
		v56 = (cx.fp as u64 + 20992);
		(((v56 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v59 = (cx.fp as u64 + 21000);
		(((v59 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v61 = (cx.fp as u64 + 21504);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v63 = (cx.fp as u64 + 15616);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v63 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v63 as u64); 8], &v4, 16);
		v66 = add64(v47, splat64(56u64 as u64));
		(((v56 as u64)) as *mut u64).write_unaligned(0u64);
		(((v59 as u64)) as *mut i64).write_unaligned(v50);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v61 as u64) as *mut u8, 16); }
		v70 = (cx.fp as u64 + 16128);
		{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v70 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v70 as u64); 8], &v4, 16);
		v73 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 12884, 88);
		v78 = add64(a1, splat64(20u64 as u64));
		v79 = lda_u32(v78, v4);
		{ let i = words2(iota(0)); stj_u32(v4, v79, |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v4, splat(0u32 as u32), splat(v15 as u32), splat(v15 as u32), splat64(v30 as u64), splat64(v30 as u64), splat64(v30 as u64), splat(v15 as u32), splat(v15 as u32), splat(if false { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v94 = any(&v84);
				if v94 {
					v104 = mul_r(v85, splat(128u32 as u32));
					v105 = lda_u32(v78, v84);
					v107 = clt_r(v104, v105);
					v108 = and_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b13: {
							v113 = lda_u32(add64(a1, splat64(24u64 as u64)), v108);
							v115 = lda_u32(add64(a1, splat64(28u64 as u64)), v108);
							v117 = add_r(v113, mul_r(v85, v115));
							v118 = lda_u32(v78, v108);
							v119 = sub_r(v118, v104);
							v121 = clt_r(splat(128u32 as u32), v119);
							v122 = and_r(v108, v121);
							v123 = bic_r(v108, v121);
							v125 = bsl_r(v123, v119, bsl_r(v122, splat(128u32 as u32), v86));
							v126 = bsl_r(v108, v125, v87);
							v129 = lda_u64(add64(v46, cat_w(v117, R([vdupq_n_u32(0); 2]))), v108);
							v133 = lda_u64(add64(v46, cat_w(add_r(v117, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
							v134 = fla(cx.fp as u64 + 18176, 16);
							v138 = lda_u64(add64(v46, cat_w(add_r(v117, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
							{ let i = words2(iota(0)); stj_u64(v108, v138, |j| (((cx.fp as u64 + 18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v140 = fla(cx.fp as u64 + 18184, 16);
							v144 = lda_u64(add64(v46, cat_w(add_r(v117, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
							{ let i = words2(iota(0)); stj_u64(v108, v144, |j| (((cx.fp as u64 + 18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v146 = fla(cx.fp as u64 + 18688, 16);
							v150 = lda_u64(add64(v46, cat_w(add_r(v117, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
							{ let i = words2(iota(0)); stj_u64(v108, v150, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 18696, 16);
							v156 = lda_u64(add64(v46, cat_w(add_r(v117, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
							{ let i = words2(iota(0)); stj_u64(v108, v156, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v161 = lda_u32(add64(v46, cat_w(add_r(v117, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
							v164 = add64(v46, cat_w(add_r(v117, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
							v165 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
							sta_u64(v164, v108, v165);
							v169 = add64(v46, cat_w(add_r(v117, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
							v170 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
							sta_u32(v169, v108, v170);
							v172 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v174 = lt64s(v129, v172);
							v175 = and_r(v108, v174);
							v176 = bic_r(v108, v174);
							v177 = bsl_w(v175, v129, v88);
							v178 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
							v179 = bsl_w(v176, v178, v177);
							{ let i = words2(iota(0)); stj_u64(v108, v179, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v181 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v183 = lt64s(v181, v133);
							v184 = and_r(v108, v183);
							v185 = bic_r(v108, v183);
							v186 = bsl_w(v184, v133, v89);
							v187 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
							v188 = bsl_w(v185, v187, v186);
							{ let i = words2(iota(0)); stj_u64(v108, v188, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v190 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v192 = lt64s(v190, v129);
							v193 = and_r(v108, v192);
							v194 = bic_r(v108, v192);
							v195 = bsl_w(v193, v129, v90);
							v196 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
							v197 = bsl_w(v194, v196, v195);
							{ let i = words2(iota(0)); stj_u64(v108, v197, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
							v199 = fla(cx.fp as u64 + 19456, 16);
							v200 = (l64(v55)[first(&v108)] as u64);
							v202 = eq64(v55, splat64(v200 as u64));
							v203 = bic_r(v108, v202);
							v204 = (l64(v134)[first(&v108)] as u64);
							v206 = eq64(v134, splat64(v204 as u64));
							v207 = bic_r(v108, v206);
							v208 = orr_r(v203, v207);
							v209 = any(&v208);
							if v209 {
								i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v55, v134);
								v213 = fla(cx.fp as u64 + 22528, 16);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v108, 16);
								break 'b13;
							} else {
								i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v200, v204);
								v217 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19456), iota(0), 16), [(v217 as u64); 8], &v108, 16);
								break 'b13;
							}
						}
						'b19: {
							cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 19456), iota(0), 16), &v108, 16);
							v221 = fla(cx.fp as u64 + 19968, 16);
							v222 = (l64(v66)[first(&v108)] as u64);
							v224 = eq64(v66, splat64(v222 as u64));
							v225 = bic_r(v108, v224);
							v226 = (l64(v146)[first(&v108)] as u64);
							v228 = eq64(v146, splat64(v226 as u64));
							v229 = bic_r(v108, v228);
							v230 = orr_r(v225, v229);
							v231 = any(&v230);
							if v231 {
								i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v66, v146);
								v234 = fla(cx.fp as u64 + 22528, 16);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 22528), iota(0), 16), &v108, 16);
								break 'b19;
							} else {
								if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v108, v222, v226);
								v238 = (cx.fp as u64 + 22528);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v238 as u64); 8], &v108, 16);
								break 'b19;
							}
						}
						cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 19968), iota(0), 16), &v108, 16);
						v242 = and_r(v161, splat(65535u32 as u32));
						v243 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
						{ let i = words2(iota(0)); stj_u32(v108, add_r(v243, v242), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v246 = cat_w(v126, R([vdupq_n_u32(0); 2]));
						v247 = v133;
						v249 = sub64(v247, v129);
						v250 = { let w0 = l64(v249); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
						v252 = bsl_r(v108, (lo::<2, 4>(v250)), v91);
						v254 = bsl_r(v108, sub_r(splat(64u32 as u32), v252), v92);
						v256 = mul64(v246, cat_w(v254, R([vdupq_n_u32(0); 2])));
						v257 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
						{ let i = words2(iota(0)); stj_u64(v108, add64(v257, v256), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
						v263 = bsl_r(v108, orr_r(v93, cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v93);
						if v109 {
							v266 = bsl_r(v108, add_r(v85, splat(1u32 as u32)), v85);
							(v84, v85, v86, v87, v88, v89, v90, v91, v92, v93) = (v108, v266, v125, v126, v179, v188, v197, v252, v254, v263);
							continue 'l3;
						} else {
							v96 = v263;
							break 'b8;
						}
					} else {
						v96 = v93;
						break 'b8;
					}
				} else {
					v96 = v93;
					break 'b8;
				}
			}
			'b14: {
				v97 = fla(cx.fp as u64 + 12824, 88);
				v98 = lda_u32(v78, v4);
				v100 = ceq_r(v98, splat(0u32 as u32));
				v101 = bic_r(v4, v100);
				v102 = any(&v101);
				if v102 {
					v269 = i62f018471b542aea(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v101, a0, a1, splat(0u32 as u32));
					v270 = bsl_w(v101, v269, splat64((0i64 as i64) as u64));
					v273 = v270;
					break 'b14;
				} else {
					v273 = splat64((0i64 as i64) as u64);
					break 'b14;
				}
			}
			'b20: {
				{ let i = words2(iota(0)); stj_u64(v4, v273, |j| (((cx.fp as u64 + 12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
				v275 = fla(cx.fp as u64 + 12832, 88);
				v276 = lda_u32(v78, v4);
				v278 = ceq_r(v276, splat(0u32 as u32));
				v279 = bic_r(v4, v278);
				v280 = any(&v279);
				if v280 {
					v282 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
					v283 = lda_u32(v78, v279);
					v285 = i62f018471b542aea(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, a0, a1, sub_r(v283, splat(1u32 as u32)));
					v286 = lda_u32(v78, v279);
					v287 = i6dae0164186af02d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v279, v282, v285, v286);
					v288 = bsl_w(v279, v287, splat64((0i64 as i64) as u64));
					v291 = v288;
					break 'b20;
				} else {
					v291 = splat64((0i64 as i64) as u64);
					break 'b20;
				}
			}
			{ let i = words2(iota(0)); stj_u64(v4, v291, |j| (((cx.fp as u64 + 12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v294 = add64(v46, cat_w(a2, R([vdupq_n_u32(0); 2])));
			v295 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
			sta_u64(v294, v4, v295);
			v299 = add64(v46, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v300 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
			sta_u64(v299, v4, v300);
			v304 = add64(v46, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
			v305 = fla(cx.fp as u64 + 12840, 88);
			v306 = ld_u64(((cx.fp as u64 + 12840)) as *const u8, iota(0), 88);
			sta_u64(v304, v4, v306);
			v310 = add64(v46, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
			v311 = fla(cx.fp as u64 + 12848, 88);
			v312 = ld_u64(((cx.fp as u64 + 12848)) as *const u8, iota(0), 88);
			sta_u64(v310, v4, v312);
			v316 = add64(v46, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
			v317 = fla(cx.fp as u64 + 12856, 88);
			v318 = ld_u64(((cx.fp as u64 + 12856)) as *const u8, iota(0), 88);
			sta_u64(v316, v4, v318);
			v322 = add64(v46, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
			v323 = fla(cx.fp as u64 + 12864, 88);
			v324 = ld_u64(((cx.fp as u64 + 12864)) as *const u8, iota(0), 88);
			sta_u64(v322, v4, v324);
			v328 = add64(v46, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
			v329 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
			sta_u64(v328, v4, v329);
			v333 = add64(v46, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
			v334 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
			sta_u32(v333, v4, v334);
			v338 = add64(v46, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
			v339 = ld_u32(((cx.fp as u64 + 12884)) as *const u8, iota(0), 88);
			sta_u32(v338, v4, v339);
			v343 = add64(v46, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2])));
			v344 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
			sta_u64(v343, v4, v344);
			v348 = add64(v46, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2])));
			v349 = ld_u64(((cx.fp as u64 + 12824)) as *const u8, iota(0), 88);
			sta_u64(v348, v4, v349);
			v353 = add64(v46, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2])));
			v354 = ld_u64(((cx.fp as u64 + 12832)) as *const u8, iota(0), 88);
			sta_u64(v353, v4, v354);
			v358 = add64(v46, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
			v359 = v96;
			v360 = bic_r(v4, v359);
			sta_u32(v358, v4, bsl_r(v360, splat(0u32 as u32), splat(1u32 as u32)));
			return ;
		}
	} else {
		iea19c144db602138(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v34, v38, a2);
		return ;
	}
}

/// `consolidate_digests_items_inner`, called.
pub(super) unsafe fn i2727c0943f46408f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ib03c8e945098c989(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i274b848bb4db84cf(cx: Cx) {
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
	i55f029586ba511da(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_index_room`, called.
pub(super) unsafe fn i275aaaae5514b05e(cx: Cx, k: R<2>, a0: u64) -> u32 {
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

/// `intern_hash`'s chunk of every lane.
pub(super) unsafe fn i27c4d467c27a4158(cx: Cx) {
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
	i0129aac839f59b59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_header`'s chunk of every lane.
pub(super) unsafe fn i27e2beea68d349ed(cx: Cx) {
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
	if6ef841751e16756(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn i283d42e975a2f1ed(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

