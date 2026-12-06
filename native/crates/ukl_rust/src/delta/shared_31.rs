//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_ixopen`, called.
pub(super) unsafe fn i6bb6ac4a6d0c8f8a(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: u64;
	let mut v79: R<4>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v90: u32;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v252: u32;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v26 = fla((cx.fp as u64).wrapping_add(256), 480);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, 0u32, v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = i932507cafdad7839(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), v26, splat(v30 as u32));
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = (v30 as u64);
				v44 = v43.wrapping_mul(4u64);
				v46 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words2(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(splat(v54 as u32), v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v75 = (2u32.wrapping_mul(v54) as u64);
								v76 = add64(v73, splat64(v75 as u64));
								v77 = add64(v26, splat64(56u64 as u64));
								v78 = v43.wrapping_mul(32u64);
								v79 = add64(v77, splat64(v78 as u64));
								v81 = ((v54 as u64)).wrapping_mul(4u64);
								v83 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v78 as u64)).wrapping_add((v81 as u64))) as *const u8, iota(0), 480);
								{ let i = words2(v41); stj_u16(v67, and_r(v83, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v75 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v90 = v54.wrapping_add(1u32);
									(v53, v54) = (v86, v90);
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
						v57 = bic_r(v37, v31);
						v58 = fla((cx.fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(splat(v30 as u32), v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v95 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
								v98 = cne_r(and_r(v95, splat(2u32 as u32)), splat(0u32 as u32));
								v99 = and_r(v62, v98);
								v100 = bic_r(v62, v98);
								v101 = any(&v99);
								if v101 {
									v110 = fla((cx.fp as u64).wrapping_add(476), 480);
									v111 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v114 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v111, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v117 = v114;
									break 'b19;
								} else {
									v117 = splat(v17 as u32);
									break 'b19;
								}
							}
							v118 = bsl_r(v100, splat(0u32 as u32), v117);
							v121 = cne_r(and_r(v95, splat(4u32 as u32)), splat(0u32 as u32));
							v122 = and_r(v62, v121);
							v123 = bic_r(v62, v121);
							v124 = fla((cx.fp as u64).wrapping_add(476), 480);
							v125 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v126 = bsl_r(v123, splat(0u32 as u32), v125);
							v127 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v129 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(4u32 as u32), v127), 8u32);
							v131 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v118), 8u32);
							v132 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v126, 8u32);
							v133 = ceq_r(v129, splat(4294967295u32 as u32));
							v135 = orr_r(v133, ceq_r(v131, splat(4294967295u32 as u32)));
							v138 = orr_r(v135, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = and_r(v62, v138);
							v140 = orr_r(v31, v139);
							v141 = bic_r(v62, v140);
							v142 = any(&v141);
							if v142 {
								v144 = add_r(v41, splat(4u32 as u32));
								{ let i = words2(v144); stj_u32(v141, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v148 = add_r(v41, splat(40u32 as u32));
								v149 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, v148, v129, v149, 4u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(56u32 as u32)), v131, v118, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(72u32 as u32)), v132, v126, 1u32);
								(v104, v105) = (v141, v140);
								break 'b18;
							} else {
								(v104, v105) = (v7, v140);
								break 'b18;
							}
						} else {
							(v104, v105) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v106 = bic_r(v57, v104);
						v107 = bic_r(v106, v105);
						v108 = any(&v107);
						if v108 {
							'b27: {
								v157 = ceq_r(v46, splat(1u32 as u32));
								v158 = v157;
								v159 = and_r(v107, v158);
								v160 = fla((cx.fp as u64).wrapping_add(472), 480);
								v161 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v162 = add_r(v161, splat(32u32 as u32));
								v165 = ld_u32(base_on(&v159, 0u64.wrapping_add((a0 as u64))), ix_on(v159, v162), 1);
								v167 = and_r(v157, ceq_r(v165, splat(1u32 as u32)));
								v168 = v167;
								v169 = and_r(v107, v168);
								v170 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v174 = ld_u16(base_on(&v169, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v169, v170), 1);
								v175 = v174;
								v176 = add64(v26, splat64(56u64 as u64));
								v177 = v43.wrapping_mul(32u64);
								v180 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v177 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 480);
								v183 = and_r(v167, ceq_r(v175, v180));
								v184 = and_r(v107, v183);
								v185 = any(&v184);
								if v185 {
									v192 = add_r(v41, splat(4u32 as u32));
									{ let i = words2(v192); stj_u32(v184, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v196 = orr_r(v104, v184);
									v199 = v196;
									break 'b27;
								} else {
									v199 = v104;
									break 'b27;
								}
							}
							v200 = bic_r(v107, v199);
							v201 = bic_r(v200, v105);
							v202 = any(&v201);
							if v202 {
								v204 = fla((cx.fp as u64).wrapping_add(484), 480);
								v205 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v208 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v205, splat(1u32 as u32))), 8u32);
								v209 = fla((cx.fp as u64).wrapping_add(476), 480);
								v210 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v212 = cgt_r(v210, splat(1u32 as u32));
								v213 = and_r(v201, v212);
								v214 = bic_r(v201, v212);
								v215 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v218 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v214, splat(1u32 as u32), v215)), 8u32);
								v219 = ceq_r(v208, splat(4294967295u32 as u32));
								v222 = orr_r(v219, ceq_r(v218, splat(4294967295u32 as u32)));
								v223 = and_r(v201, v222);
								v224 = orr_r(v105, v223);
								v225 = bic_r(v201, v199);
								v226 = bic_r(v225, v224);
								v227 = any(&v226);
								if v227 {
									v230 = add_r(v41, splat(24u32 as u32));
									v232 = add64(splat64(a0 as u64), cat_w(v230, R([vdupq_n_u32(0); 2])));
									v233 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words2(v230); stj_u64(v226, cat_w(sub_r(v233, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v237 = add_r(v41, splat(32u32 as u32));
									v238 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v237, v208, add_r(v238, splat(1u32 as u32)), 4u32);
									v241 = add_r(v41, splat(40u32 as u32));
									v242 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v241, v218, v242, 4u32);
									v244 = add_r(v41, splat(48u32 as u32));
									v245 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v247 = add_r(v218, mul_r(splat(4u32 as u32), v245));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v244, v247, v248, 4u32);
									v188 = v224;
									break 'b26;
								} else {
									v188 = v224;
									break 'b26;
								}
							} else {
								v188 = v105;
								break 'b26;
							}
						} else {
							v188 = v105;
							break 'b26;
						}
					}
					v189 = bic_r(v37, v188);
					v190 = any(&v189);
					if v190 {
						v252 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v189, v252, v188);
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

/// `wv_flips`, called.
pub(super) unsafe fn i6be2ab565750be55(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v55: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = ib69119d979c66d2f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = ib69119d979c66d2f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `merge_enc_items`'s chunk of every lane.
pub(super) unsafe fn i6c083b5fb280557c(cx: Cx) {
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
	i799dae07a642d494(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_settled`, called.
pub(super) unsafe fn i6c0d12dd9a50236d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v31 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v37 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v81 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v75);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 2]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `drop_parts_drop_items`'s chunk of every lane.
pub(super) unsafe fn i6c11f5a72d7eb72a(cx: Cx) {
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
	if7812ef3e026f5b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xfits`, called.
pub(super) unsafe fn i6c24854152242c70(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v32: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(splat(v25 as u32), v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v47 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25)));
						v48 = add_r(a1, splat(v47 as u32));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i1d1ad0241cfab505(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = ic6c665e446bdd0ea(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = i00b2648c02f8eec9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = i1d1ad0241cfab505(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, v22, a2, a3, a4, v25);
									v90 = i74c19393e838c94a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, a1, v25);
									v92 = bsl_r(v80, ne64(v89, v90), v78);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v78;
									break 'b15;
								}
							}
							v96 = v95;
							v97 = and_r(v55, v96);
							v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v74);
							v99 = orr_r(v75, v97);
							(v84, v85) = (v99, v98);
							break 'b14;
						} else {
							(v84, v85) = (v75, v74);
							break 'b14;
						}
					}
					v86 = bic_r(v41, v84);
					v87 = any(&v86);
					if v87 {
						v101 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v86, v101, v85, v84);
						continue 'l1;
					} else {
						(v30, v31) = (v84, v85);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `text_next`, called.
pub(super) unsafe fn i6c2de6dd20960d11(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v5: R<2>;
	let mut v11: R<2>;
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
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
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
		v11 = R([vdupq_n_u32(0); 2]);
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
							v101 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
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
															v135 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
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
													v143 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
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
												v147 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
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
											v151 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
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
										v155 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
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
										v159 = i0cf13401798a294c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = 4294967295u32;
											break 'b51;
										} else {
											v164 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, v159, a2);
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
								v172 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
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

/// `merge_encplan_items`'s chunk of every lane.
pub(super) unsafe fn i6c3e9a01ee60f790(cx: Cx) {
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
	ia2efdb5fd24439f6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_reads_none`, called.
pub(super) unsafe fn i6cb1b1828b1e6a1d(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `ix_of`, called.
pub(super) unsafe fn i6cbeaa4e852149b6(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v44: bool;
	let mut v46: u64;
	let mut v51: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v8 = (cx.fp as u64).wrapping_add(7168);
		v9 = (cx.fp as u64).wrapping_add(22528);
		i3b6ea57562626540(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0);
		v11 = (cx.fp as u64).wrapping_add(68608);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 216);
		v14 = (cx.fp as u64).wrapping_add(7384);
		v16 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		(((v14 as u64)) as *mut u32).write_unaligned(((v16 as u32)));
		v19 = v8.wrapping_add(232u64);
		v20 = (cx.fp as u64).wrapping_add(29440);
		i4dbdef45f14710b7(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, a0, a1);
		v22 = (cx.fp as u64).wrapping_add(70144);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 248);
		core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 248);
		v25 = (cx.fp as u64).wrapping_add(7388);
		v26 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(52736), ..cx }, v1, v19);
		(((v25 as u64)) as *mut u32).write_unaligned(v26);
		v28 = (cx.fp as u64).wrapping_add(7392);
		v29 = (((v14 as u64)) as *const u32).read_unaligned();
		v33 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v28 as u64)) as *mut u32).write_unaligned(v33);
		v35 = (cx.fp as u64).wrapping_add(7396);
		(((v35 as u64)) as *mut u32).write_unaligned(1u32);
		v37 = (((v35 as u64)) as *const u32).read_unaligned();
		v38 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((v37 < v38)) {
			'l3: loop {
				v41 = (((v35 as u64)) as *const u32).read_unaligned();
				(((v35 as u64)) as *mut u32).write_unaligned(v41.wrapping_mul(2u32));
				v44 = any(&v1);
				if v44 {
					v51 = (((v35 as u64)) as *const u32).read_unaligned();
					v52 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v51 < v52)) {
						continue 'l3;
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v8 as u64) as *const u8, (v46 as u64) as *mut u8, 480);
	return ;
}

/// `semi_row`, called.
pub(super) unsafe fn i6d140b0bd178a536(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: bool, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v139: R<2>;
	let mut v125: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v168: u32;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v194: R<2>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v183: u32;
	let mut v185: u32;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<4>;
	let mut v206: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v226: u32;
	let mut v228: u32;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v241: R<4>;
	let mut v245: R<4>;
	let mut v248: R<4>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v19 = (cx.fp as u64).wrapping_add(6656);
		v20 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v30 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
		core::ptr::copy((v32 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v30 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		core::ptr::copy((v46 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = cne_r(v54, splat(4294967295u32 as u32));
		v56 = v55;
		v57 = and_r(v0, v56);
		v58 = any(&v57);
		if v58 {
			'b6: {
				v60 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v61 = (l64(a0)[first(&v57) & 7] as u64);
				v63 = eq64(a0, splat64(v61 as u64));
				v64 = bic_r(v57, v63);
				v65 = any(&v64);
				if v65 {
					i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v54);
					v78 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v57, 80);
					break 'b6;
				} else {
					i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, v61, v54);
					v82 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v57, 80);
					break 'b6;
				}
			}
			v85 = i931f5fd36f603f78(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, splat(v53 as u32), v54, v60, a3);
			v86 = bsl_r(v57, v85, v55);
			v68 = v86;
			break 'b5;
		} else {
			v68 = v55;
			break 'b5;
		}
	}
	'b11: {
		v69 = (cx.fp as u64).wrapping_add(6660);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		v71 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, splat(v70 as u32), a3);
		v72 = cne_r(v71, splat(4294967295u32 as u32));
		v73 = v72;
		v74 = and_r(v0, v73);
		v75 = any(&v74);
		if v75 {
			'b12: {
				v88 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v89 = (l64(a0)[first(&v74) & 7] as u64);
				v91 = eq64(a0, splat64(v89 as u64));
				v92 = bic_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, v71);
					v104 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v74, 80);
					break 'b12;
				} else {
					i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, v89, v71);
					v108 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v74, 80);
					break 'b12;
				}
			}
			v111 = i931f5fd36f603f78(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, splat(v70 as u32), v71, v88, a3);
			v112 = bsl_r(v74, v111, v72);
			v96 = v112;
			break 'b11;
		} else {
			v96 = v72;
			break 'b11;
		}
	}
	'b17: {
		v99 = and_r(v68, ceq_r(v96, R([vdupq_n_u32(0); 2])));
		v100 = and_r(v0, v99);
		v101 = any(&v100);
		if v101 {
			'b18: {
				v114 = (((v19 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v100, splat(v114 as u32));
				v116 = (!a2);
				if v116 {
					v139 = splat(if v116 { u32::MAX } else { 0 });
					break 'b18;
				} else {
					'b23: {
						v125 = (((v35 as u64)) as *const u32).read_unaligned();
						v127 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = (((v19 as u64)) as *const u32).read_unaligned();
						v130 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v131 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, a0, splat(v128 as u32), a3);
						v132 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v133 = (l64(a0)[first(&v100) & 7] as u64);
						v135 = eq64(a0, splat64(v133 as u64));
						v136 = bic_r(v100, v135);
						v137 = any(&v136);
						if v137 {
							i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, a0, v131);
							v145 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v100, 80);
							break 'b23;
						} else {
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, v133, v131);
							v149 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v100, 80);
							break 'b23;
						}
					}
					v152 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, v132, a3, splat(v130 as u32));
					v153 = iecab33740f127554(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v100, a0, v125, v127, v152);
					v157 = bsl_r(v100, cne_r(and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v116 { u32::MAX } else { 0 }));
					v139 = v157;
					break 'b18;
				}
			}
			v140 = v139;
			v141 = bic_r(v100, v140);
			v142 = bsl_r(v141, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v119, v120) = (v100, v142);
			break 'b17;
		} else {
			(v119, v120) = (v6, splat(v16 as u32));
			break 'b17;
		}
	}
	'b26: {
		v121 = bic_r(v0, v119);
		v122 = any(&v121);
		if v122 {
			'b29: {
				v159 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
				v161 = and_r(v96, v159);
				v162 = and_r(v121, v161);
				v163 = any(&v162);
				if v163 {
					'b30: {
						v168 = (((v69 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v162, splat(v168 as u32));
						v170 = (!a2);
						if v170 {
							v194 = splat(if v170 { u32::MAX } else { 0 });
							break 'b30;
						} else {
							'b35: {
								v179 = (cx.fp as u64).wrapping_add(7172);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v182 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v183 = (((v69 as u64)) as *const u32).read_unaligned();
								v185 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v186 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, a0, splat(v183 as u32), a3);
								v187 = fla((cx.fp as u64).wrapping_add(16128), 80);
								v188 = (l64(a0)[first(&v162) & 7] as u64);
								v190 = eq64(a0, splat64(v188 as u64));
								v191 = bic_r(v162, v190);
								v192 = any(&v191);
								if v192 {
									i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, a0, v186);
									v202 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v162, 80);
									break 'b35;
								} else {
									i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, v188, v186);
									v206 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v162, 80);
									break 'b35;
								}
							}
							v209 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, v187, a3, splat(v185 as u32));
							v210 = iecab33740f127554(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v162, a0, v180, v182, v209);
							v214 = bsl_r(v162, cne_r(and_r(cne_r(v210, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v170 { u32::MAX } else { 0 }));
							v194 = v214;
							break 'b30;
						}
					}
					v195 = v194;
					v196 = bic_r(v162, v195);
					v198 = bsl_r(v162, bsl_r(v196, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v120);
					v199 = orr_r(v119, v162);
					(v173, v174) = (v199, v198);
					break 'b29;
				} else {
					(v173, v174) = (v119, v120);
					break 'b29;
				}
			}
			v175 = bic_r(v121, v173);
			v176 = any(&v175);
			if v176 {
				v218 = orr_r(v159, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v219 = and_r(v175, v218);
				v220 = bsl_r(v219, splat((0i64 as i32) as u32), v174);
				v221 = orr_r(v173, v219);
				v222 = bic_r(v175, v221);
				v223 = any(&v222);
				if v223 {
					'b40: {
						v226 = (((v69 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v222, splat(v226 as u32));
						v228 = (((v69 as u64)) as *const u32).read_unaligned();
						v230 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v231 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, a0, splat(v228 as u32), a3);
						v232 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v233 = (l64(a0)[first(&v222) & 7] as u64);
						v235 = eq64(a0, splat64(v233 as u64));
						v236 = bic_r(v222, v235);
						v237 = any(&v236);
						if v237 {
							i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, a0, v231);
							v241 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v222, 80);
							break 'b40;
						} else {
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, v233, v231);
							v245 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v222, 80);
							break 'b40;
						}
					}
					v248 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, v232, a3, splat(v230 as u32));
					v249 = (((v35 as u64)) as *const u32).read_unaligned();
					v250 = a1.wrapping_add(44u64);
					v251 = (((v250 as u64)) as *const u32).read_unaligned();
					v252 = iecab33740f127554(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v222, a0, v249, v251, v248);
					v254 = and_r(cne_r(v252, splat(4294967295u32 as u32)), splat(1));
					v255 = (cx.fp as u64).wrapping_add(7172);
					v256 = (((v255 as u64)) as *const u32).read_unaligned();
					v257 = (((v250 as u64)) as *const u32).read_unaligned();
					v258 = iecab33740f127554(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v222, a0, v256, v257, v248);
					v260 = and_r(cne_r(v258, splat(4294967295u32 as u32)), splat(1));
					v262 = ceq_r(v260, v254);
					v263 = and_r(v222, v262);
					v264 = bsl_r(v263, splat((0i64 as i32) as u32), v220);
					v265 = orr_r(v221, v263);
					v266 = bic_r(v222, v265);
					v268 = cne_r(v260, splat(v52 as u32));
					v269 = bic_r(v266, v268);
					v271 = bsl_r(v266, bsl_r(v269, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v264);
					v166 = v271;
					break 'b26;
				} else {
					v166 = v220;
					break 'b26;
				}
			} else {
				v166 = v174;
				break 'b26;
			}
		} else {
			v166 = v120;
			break 'b26;
		}
	}
	return v166;
}

/// `merge_rowsout_inner`, called.
pub(super) unsafe fn i6d2d7295adea07c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(107008);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				ia3971b5ce5c0acda(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(110080), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(110080), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(93184), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(93184), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v134 = (((v126 as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v134);
				v136 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v138 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v56, v138);
				v140 = fla((cx.fp as u64).wrapping_add(90112), 64);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v142 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v103);
				v145 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, splat64(v139 as u64), v115, v144);
				v147 = fla((cx.fp as u64).wrapping_add(116224), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(116224), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v151 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v153 = lda_u32(add64(v151, splat64(0u64 as u64)), v103);
				v155 = clt_r(v84, v153);
				v156 = and_r(v103, v155);
				v157 = any(&v156);
				if v157 {
					icb8bdf1eeb96f28a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v156, v115, v125, v84);
					i1401bd303dca2b8a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v156, v115, v125, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v164 = fla((cx.fp as u64).wrapping_add(44800), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v115);
				v166 = fla((cx.fp as u64).wrapping_add(105984), 216);
				cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(105984), &v103, 216);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
				v169 = fla((cx.fp as u64).wrapping_add(51712), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(105984), &v103, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v176 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
				v178 = lda_u32(add64(v176, splat64(4u64 as u64)), v103);
				v181 = clt_r(v84, mul_r(v174, v178));
				v182 = and_r(v103, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((cx.fp as u64).wrapping_add(58624), 480);
					i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v182, v115, splat64(v135 as u64));
					v187 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(127488), &v182, 480);
					i2aa7a2b7187706ad(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v182, splat64(v135 as u64), v136, v185, v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v192 = iea22d3136f54a87d(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v103, v122);
			cpyb((cx.fp as u64).wrapping_add(90112), (cx.fp as u64).wrapping_add(33792), &v103, 64);
			v194 = ld_u64(((cx.fp as u64).wrapping_add(90112)) as *const u8, iota(0), 64);
			v196 = lda_u32(add64(v194, splat64(4u64 as u64)), v103);
			v199 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v196, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			(v201, v202) = (v103, splat(1u32 as u32));
			'l17: loop {
				'b22: {
					v203 = any(&v201);
					if v203 {
						v212 = clt_r(v202, v199);
						v213 = and_r(v201, v212);
						v214 = any(&v213);
						if v214 {
							v218 = bsl_r(v213, mul_r(v202, splat(2u32 as u32)), v202);
							(v201, v202) = (v213, v218);
							continue 'l17;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v207 = clt_r(v84, mul_r(v192, v202));
				v208 = and_r(v103, v207);
				v209 = any(&v208);
				if v209 {
					v221 = fla((cx.fp as u64).wrapping_add(73984), 480);
					i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v208, v115, splat64(v135 as u64));
					v223 = fla((cx.fp as u64).wrapping_add(127488), 480);
					cpyb((cx.fp as u64).wrapping_add(73984), (cx.fp as u64).wrapping_add(127488), &v208, 480);
					iefe128a39eca362f(Cx { fp: cx.fp.wrapping_add(90112), ..cx }, v208, v115, splat64(v135 as u64), v221, v84);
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

/// `wave_head_settle_items_inner`, called.
pub(super) unsafe fn i6d327a813dc3f5c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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

/// `own_get`, called.
pub(super) unsafe fn i6d37b76d6f2254bc(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = id045b6a276bb629b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i7fcb8437cff69f39(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn i6d51248c4e173bdc(cx: Cx) {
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
	ib1b7b2f267138f55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn i6d707d6dd42ea61d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v175: R<2>;
	let mut v181: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v240: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v247: R<4>;
	let mut v249: u64;
	let mut v286: u32;
	let mut v288: R<4>;
	let mut v293: R<4>;
	let mut v294: i32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v274: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: u64;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: u64;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u32;
	let mut v342: R<4>;
	let mut v345: u64;
	let mut v346: u32;
	let mut v347: u32;
	let mut v349: u64;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	v8 = k;
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = ia45dc6882e711f5e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	v67 = ceq_r(v65, splat(4294967295u32 as u32));
	v68 = and_r(v8, v67);
	v69 = bic_r(v8, v68);
	v70 = any(&v69);
	if v70 {
		'b5: {
			v72 = (words2(v65)[first(&v69) & 7] as u32);
			v73 = i1742a06651263f0e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v69, a5, a3, v72);
			v75 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
			v76 = mul_r(v65, v75);
			v79 = add64(splat64(a1 as u64), mul64(cat_w(v76, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v81 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
			v82 = mul_r(v65, v81);
			v84 = add64(splat64(a2 as u64), cat_w(v82, R([vdupq_n_u32(0); 2])));
			v88 = mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v90 = mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v91 = add64(splat64(a4 as u64), v90);
			v92 = add64(splat64(a5 as u64), v90);
			v95 = add_r(mul_r(sub_r(splat(a27 as u32), v73), splat(8u32 as u32)), a28);
			v96 = lda_u32(a3, v69);
			v101 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v69);
			v102 = cge_r(v95, v101);
			v103 = v102;
			v104 = bic_r(v69, v103);
			v105 = any(&v104);
			if v105 {
				v109 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v104, v88), 4);
				v110 = cne_r(v109, splat(0u32 as u32));
				v111 = v110;
				v112 = bic_r(v104, v111);
				v114 = ld_u32(base_on(&v112, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v112, v88), 4);
				v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
				v120 = v117;
				break 'b5;
			} else {
				v120 = v102;
				break 'b5;
			}
		}
		v121 = v120;
		v122 = and_r(v69, v121);
		v123 = orr_r(v68, v122);
		v124 = bic_r(v69, v123);
		v125 = any(&v124);
		if v125 {
			v128 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v124, v76), 4);
			v129 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v59, v128);
			v131 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v124, v76), 4);
			v132 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v59, v131);
			v134 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v124, v82), 1);
			v136 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v124, v82), 1);
			v137 = (words2(v134)[first(&v124) & 7] as u32);
			v138 = (words2(v136)[first(&v124) & 7] as u32);
			v139 = i6c0d12dd9a50236d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v124, v129, v132, v95, v137, v138);
			v140 = mul_r(splat(8u32 as u32), v95);
			v146 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v124);
			v147 = ceq_r(v139, splat(4294967295u32 as u32));
			v150 = orr_r(v147, ceq_r(v146, splat(268435455u32 as u32)));
			v151 = and_r(v124, v150);
			v152 = orr_r(v123, v151);
			v153 = bic_r(v124, v152);
			v154 = any(&v153);
			if v154 {
				v161 = add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
				v162 = lda_u32(v161, v153);
				v168 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
				v169 = mul_r(splat(8u32 as u32), v168);
				v175 = lda_u32(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
				v181 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
				v187 = lda_u32(add64(v129, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v169, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v153);
				v188 = cne_r(v162, splat(6u32 as u32));
				v189 = ceq_r(v162, splat(6u32 as u32));
				v190 = ceq_r(v162, splat(7u32 as u32));
				v191 = orr_r(v189, v190);
				v192 = v190;
				v193 = and_r(v153, v192);
				v194 = bic_r(v153, v192);
				v200 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v193);
				v201 = bsl_r(v194, v146, v200);
				v203 = ceq_r(v201, splat(268435455u32 as u32));
				v204 = and_r(v153, v203);
				v205 = orr_r(v152, v204);
				v206 = bic_r(v153, v205);
				v207 = any(&v206);
				if v207 {
					v214 = lda_u32(add64(v79, mul64(cat_w(add_r(splat(2u32 as u32), v139), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v206);
					v215 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v59, v214);
					(v218, v219) = (v206, 0u32);
					'l12: loop {
						'b17: {
							v220 = any(&v218);
							if v220 {
								v227 = clt_r(splat(v219 as u32), v187);
								v228 = and_r(v218, v227);
								v229 = any(&v228);
								if v229 {
									'b22: {
										v232 = fla((cx.fp as u64).wrapping_add(32256), 176);
										cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v59 as u64); 8], &v228, 176);
										v234 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v228, v232, v175, v181);
										v235 = fla((cx.fp as u64).wrapping_add(38656), 80);
										i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v228, v232, v234);
										v237 = fla((cx.fp as u64).wrapping_add(50688), 80);
										cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v228, 80);
										v239 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v228, v235, v181, splat(v219 as u32));
										v240 = v219.wrapping_add(1u32);
										v242 = clt_r(splat(v240 as u32), v187);
										v243 = and_r(v228, v242);
										v244 = any(&v243);
										if v244 {
											v247 = fla((cx.fp as u64).wrapping_add(23808), 128);
											v249 = ((v219 as u64)).wrapping_mul(8u64);
											{ let i = words2(iota(0)); stj_u64(v243, v239, |j| (((cx.fp as u64).wrapping_add(23808).wrapping_add((v249 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
											break 'b22;
										} else {
											break 'b22;
										}
									}
									'b28: {
										v254 = v188;
										v255 = and_r(v228, v254);
										v256 = any(&v255);
										if v256 {
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v255, v215, v146, splat(v219 as u32), v239);
											break 'b28;
										} else {
											break 'b28;
										}
									}
									'b34: {
										v261 = v191;
										v262 = and_r(v228, v261);
										v263 = any(&v262);
										if v263 {
											v266 = ceq_r(splat(v240 as u32), v187);
											v267 = and_r(v262, v266);
											v268 = bic_r(v262, v266);
											v274 = lda_u32(add64(v132, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v140, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v267);
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v262, v215, v201, splat(v219 as u32), bsl_w(v268, v239, cat_w(sub_r(splat(4294967295u32 as u32), v274), R([vdupq_n_u32(0); 2]))));
											break 'b34;
										} else {
											break 'b34;
										}
									}
									v281 = bic_r(v228, v205);
									v282 = any(&v281);
									if v282 {
										(v218, v219) = (v281, v240);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						'b23: {
							v222 = v188;
							v223 = and_r(v206, v222);
							v224 = any(&v223);
							if v224 {
								v286 = ((-1i64 as i32) as u32);
								v288 = lda_u64(add64(v215, splat64(600u64 as u64)), v223);
								v293 = add64(v215, add64(v288, cat_w(mul_r(splat(4u32 as u32), v146), R([vdupq_n_u32(0); 2]))));
								v294 = (v286 as i32);
								sta_u32(v293, v223, splat(v294 as u32));
								ia1a4ba760df99771(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v223, v215, v146, splat(v294 as u32));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						'b29: {
							v299 = v191;
							v300 = and_r(v206, v299);
							v301 = any(&v300);
							if v301 {
								v304 = lda_u64(add64(v215, splat64(600u64 as u64)), v300);
								sta_u32(add64(v215, add64(v304, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 2])))), v300, splat((1i64 as i32) as u32));
								ia1a4ba760df99771(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v300, v215, v201, splat((1i64 as i32) as u32));
								break 'b29;
							} else {
								break 'b29;
							}
						}
						v315 = cne_r(v136, splat(4u32 as u32));
						v316 = and_r(v206, v315);
						v317 = orr_r(v205, v316);
						v318 = bic_r(v206, v317);
						v319 = any(&v318);
						if v319 {
							'b39: {
								v321 = fla((cx.fp as u64).wrapping_add(27904), 56);
								v322 = add64(v79, splat64(40u64 as u64));
								v323 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v318, v76), 4);
								v324 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v59, v323);
								v325 = fla((cx.fp as u64).wrapping_add(29696), 56);
								v326 = (l64(v132)[first(&v318) & 7] as u64);
								v328 = eq64(v132, splat64(v326 as u64));
								v329 = bic_r(v318, v328);
								v330 = (l64(v324)[first(&v318) & 7] as u64);
								v332 = eq64(v324, splat64(v330 as u64));
								v333 = bic_r(v318, v332);
								v334 = orr_r(v329, v333);
								v335 = any(&v334);
								if v335 {
									v338 = (l64(v79)[first(&v318) & 7] as u64);
									v339 = (words2(v134)[first(&v318) & 7] as u32);
									v340 = (words2(v136)[first(&v318) & 7] as u32);
									i8cebfb126b5fc92a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v338, v132, v324, 2u32, v339, v340, splat64(0u64 as u64));
									v342 = fla((cx.fp as u64).wrapping_add(35840), 56);
									cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(35840), &v318, 56);
									break 'b39;
								} else {
									v345 = (l64(v79)[first(&v318) & 7] as u64);
									v346 = (words2(v134)[first(&v318) & 7] as u32);
									v347 = (words2(v136)[first(&v318) & 7] as u32);
									i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v345, v326, v330, 2u32, v346, v347, 0u64);
									v349 = (cx.fp as u64).wrapping_add(35840);
									cpy(at((cx.fp as u64).wrapping_add(29696), iota(0), 56), [(v349 as u64); 8], &v318, 56);
									break 'b39;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(29696), &v318, 56);
							v353 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v318, v76), 4);
							v354 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, v59, v353);
							v355 = fla((cx.fp as u64).wrapping_add(23808), 128);
							v356 = sub_r(v187, splat(1u32 as u32));
							v357 = R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							idacbd201a5d6efb9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v318, splat64(v59 as u64), v129, v321, v354, v139, v355, v356, splat(if true { u32::MAX } else { 0 }), orr_r(v357, add_r(v201, splat(1u32 as u32))));
							v361 = bic_r(v318, v299);
							sta_u32(v161, v318, bsl_r(v361, splat(3u32 as u32), splat(4u32 as u32)));
							v364 = and_r(v318, v299);
							v365 = any(&v364);
							if v365 {
								v367 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v364, v76), 4);
								v368 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v364, v59, v367);
								v370 = lda_u32(add64(v132, splat64(360u64 as u64)), v364);
								i0caf69501e6a5a9c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v364, v368, v370, v139, v215, v201);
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
}

/// `house_clear_inner`, called.
pub(super) unsafe fn i6d9c8e7923eec4a8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_free`, called.
pub(super) unsafe fn i6dccf071d6880e34(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i93dfcbb6e7e20a31(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words2(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = i4e8d0dbaa209b167(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i6e527249f8034f58(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn i6e56a07be986913e(cx: Cx) {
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
	ie089eb6cc79fa86c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

