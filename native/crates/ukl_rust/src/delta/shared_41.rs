//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_join_write_inner`, called.
pub(super) unsafe fn ic1282402232bd844(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<2>;
	v10 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = (cx.fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (cx.fp as u64).wrapping_add(21248);
			if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, v73, v100, v103, 8u32, v105, v107);
			v110 = (cx.fp as u64).wrapping_add(28160);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 48);
			core::ptr::copy((v108 as u64) as *const u8, (v97 as u64) as *mut u8, 48);
			v115 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v120 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v10, v122);
			v124 = bic_r(v10, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v148, v59, v153);
					v155 = i90c244eab02bea32(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v148, v129, v154, v132, v115, v142, 2u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = i7edcdac58b2a7b0b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v160, v129, v132, v115, v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v59, v182);
								v185 = ide3666f3e6ddcee9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v59, v129, v173, v176, v178, v180, v97, v132, v115, v155, 2u32, v183, and_r(v141, splat(268435455u32 as u32)));
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v59, v201);
							v204 = ide3666f3e6ddcee9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v59, v129, v192, v195, v197, v199, v97, v132, v115, v155, 2u32, v202, and_r(v141, splat(268435455u32 as u32)));
							return ;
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
	}
}

/// `ungiven_one`, called.
pub(super) unsafe fn ic1e528896dae5df0(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: i32;
	let mut v17: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v29: u32;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v45: u64;
	let mut v51: i32;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v93: R<2>;
	let mut v80: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v106: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v113: R<4>;
	let mut v114: i32;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v123: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v17 = 0i64;
		v19 = i0b6c2ba0634ec9f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v29 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v27 < v29)) {
					v37 = v27;
					break 'b6;
				} else {
					v37 = v29;
					break 'b6;
				}
			}
			'b11: {
				if v24 {
					if ((0u32 < v37)) {
						(v39, v40, v41, v42, v43) = (v23, 0u32, splat(v16 as u32), splat(0u32 as u32), v22);
						'l12: loop {
							'b19: {
								v45 = (((base_on(&v39, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v51 = (((base_on(&v39, (a3.wrapping_add(((v45.wrapping_add(((4u32.wrapping_mul(v40) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v52 = bsl_r(v39, splat(v51 as u32), v41);
								v53 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v54 = v53;
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									v68 = i4c282e3f16f62e69(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v55, a0, a1, a2, a3, v40, a4);
									v69 = bsl_r(v55, v68, v53);
									v72 = v69;
									break 'b19;
								} else {
									v72 = v53;
									break 'b19;
								}
							}
							v73 = v72;
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v42);
							v76 = orr_r(v43, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v40.wrapping_add(1u32);
								if v78 {
									if ((v80 < v37)) {
										(v39, v40, v41, v42, v43) = (v77, v80, v52, v75, v76);
										continue 'l12;
									} else {
										(v58, v59) = (v76, v75);
										break 'b11;
									}
								} else {
									(v58, v59) = (v76, v75);
									break 'b11;
								}
							} else {
								(v58, v59) = (v76, v75);
								break 'b11;
							}
						}
					} else {
						(v58, v59) = (v22, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v58, v59) = (v22, splat(0u32 as u32));
					break 'b11;
				}
			}
			v60 = bic_r(v23, v58);
			v61 = any(&v60);
			if v61 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v61 {
								if ((0u32 < a4)) {
									(v95, v96) = (0u32, splat64(v17 as u64));
									'l30: loop {
										v97 = i997796c9cc004588(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, a0, a1, a2);
										v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
										i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, a0, v97);
										v100 = fla((cx.fp as u64).wrapping_add(26624), 80);
										cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v60, 80);
										v102 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, v98, a2, splat(v95 as u32));
										v103 = bsl_w(v60, v102, v96);
										i9989f6987d66026a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, a5, a6, v95, v103);
										if v61 {
											v123 = v95.wrapping_add(1u32);
											if v61 {
												if ((v123 < a4)) {
													(v95, v96) = (v123, v103);
													continue 'l30;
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
							} else {
								break 'b27;
							}
						}
						v106 = ((-1i64 as i32) as u32);
						v108 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v109 = mul_r(splat(4u32 as u32), a6);
						v113 = add64(splat64(a5 as u64), add64(splat64(v108 as u64), cat_w(v109, R([vdupq_n_u32(0); 2]))));
						v114 = (v106 as i32);
						stg_u32_o((0u64.wrapping_add((v108 as u64)).wrapping_add((a5 as u64))) as *mut u8, v109, 1, v60, splat(v114 as u32));
						ib350e3283f0a5b62(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a5, a6, v114);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v93 = bsl_r(v60, splat(1u32 as u32), v59);
				v33 = v93;
				break 'b5;
			} else {
				v33 = v59;
				break 'b5;
			}
		} else {
			v33 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v33;
}

/// `wave_source_count_items_inner`, called.
pub(super) unsafe fn ic1ff447f71858982(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_enc_items_inner`, called.
pub(super) unsafe fn ic228ced4c4bd355a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ic3b7037129a41090(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `ic_run_start`, called.
pub(super) unsafe fn ic24a4b842d4103c8(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `phase_encplan`, called.
pub(super) unsafe fn ic24eac2f2e27f384(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v47: i64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v76: bool;
	let mut v78: u32;
	let mut v88: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v102: bool;
	let mut v120: u32;
	let mut v123: i64;
	let mut v126: i32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: i64;
	let mut v139: i32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: i64;
	let mut v149: i32;
	let mut v153: u32;
	let mut v104: u32;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v239: R<2>;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v268: R<2>;
	let mut v160: u32;
	let mut v163: i64;
	let mut v166: i32;
	let mut v170: u32;
	let mut v265: u32;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v112: u32;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v210: R<2>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v329: u32;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v342: u32;
	let mut v343: R<2>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: bool;
	let mut v348: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: bool;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v352: R<2>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u32;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v415: u32;
	let mut v416: u64;
	let mut v418: u64;
	let mut v421: i64;
	let mut v423: i64;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v231: u32;
	let mut v431: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<2>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v829: R<2>;
	let mut v830: u32;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v356: R<2>;
	let mut v360: R<2>;
	let mut v358: R<2>;
	let mut v434: R<4>;
	let mut v438: bool;
	let mut v502: bool;
	let mut v819: u32;
	let mut v836: u32;
	let mut v837: u32;
	let mut v838: u64;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u32;
	let mut v845: u32;
	let mut v846: R<2>;
	let mut v847: u32;
	let mut v848: u64;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: bool;
	let mut v223: u32;
	let mut v361: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v441: u64;
	let mut v444: u64;
	let mut v446: u64;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u32;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u64;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v871: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v873: bool;
	let mut v366: R<2>;
	let mut v504: R<4>;
	let mut v514: R<4>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u64;
	let mut v512: R<4>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v881: u32;
	let mut v883: u32;
	let mut v886: u32;
	let mut v887: R<2>;
	let mut v888: u32;
	let mut v896: u64;
	let mut v898: bool;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: bool;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v814: R<2>;
	let mut v937: u32;
	let mut v902: R<2>;
	let mut v519: bool;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v905: u32;
	let mut v907: u32;
	let mut v909: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v918: u32;
	let mut v919: R<2>;
	let mut v920: u32;
	let mut v928: u64;
	let mut v930: bool;
	let mut v934: R<2>;
	let mut v525: R<2>;
	let mut v526: u32;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v529: R<4>;
	let mut v530: R<4>;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v532: bool;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v690: u64;
	let mut v693: R<4>;
	let mut v694: R<2>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<2>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<4>;
	let mut v721: bool;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<2>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<4>;
	let mut v749: R<4>;
	let mut v750: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v566: u64;
	let mut v568: u32;
	let mut v571: R<2>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<4>;
	let mut v575: R<2>;
	let mut v761: R<2>;
	let mut v762: u32;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: u32;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: u32;
	let mut v779: R<2>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v609: R<4>;
	let mut v610: R<2>;
	let mut v611: R<4>;
	let mut v612: R<4>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v579: R<2>;
	let mut v580: u32;
	let mut v581: R<2>;
	let mut v582: R<4>;
	let mut v583: R<4>;
	let mut v584: R<4>;
	let mut v613: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v654: u32;
	let mut v586: u32;
	let mut v587: u32;
	let mut v593: u32;
	let mut v594: R<2>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u64;
	let mut v602: u64;
	let mut v606: u32;
	let mut v627: R<4>;
	let mut v637: R<4>;
	let mut v629: u64;
	let mut v630: u64;
	let mut v631: u64;
	let mut v632: u64;
	let mut v635: R<4>;
	let mut v638: R<4>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v648: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 2]);
		v47 = 0i64;
		v48 = 0u64;
		v52 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v53 = a0.wrapping_add(240u64);
		v54 = (((v53 as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v68 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v54.wrapping_add(((v56 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v54.wrapping_add(((v56.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v76 = (0u32 < v58);
		if v76 {
			v78 = 0u32;
			'l3: loop {
				v88 = 0u32;
				'l5: loop {
					'b16: {
						v89 = (cx.fp as u64).wrapping_add(12544);
						i94baae38fb9203f7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v53, v78, v88);
						v91 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 32);
						v93 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v53 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
						v95 = (cx.fp as u64).wrapping_add(57392);
						v96 = (((v95 as u64)) as *const u32).read_unaligned();
						i61e07e1575935656(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v89, v96.wrapping_add(2u32.wrapping_mul(v78).wrapping_add(v88).wrapping_mul(128u32)));
						v102 = any(&v9);
						if v102 {
							v104 = v88.wrapping_add(1u32);
							if v102 {
								if ((v104 < 2u32)) {
									v88 = v104;
									continue 'l5;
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
					if v102 {
						v112 = v78.wrapping_add(1u32);
						if v102 {
							if ((v112 < v58)) {
								v78 = v112;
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
			}
		} else {
			break 'b4;
		}
	}
	v81 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v82 = (v81 as u32);
	if ((v60 == 2u32)) {
		v120 = v82.wrapping_add(8u32);
		v123 = (((v120 & ((!3u32)))) as i64);
		v126 = (((a1.wrapping_add(((v120 as u64))) as u64)) as *const i32).read_unaligned();
		v130 = (v123.wrapping_add((((v126 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v62)) {
			(v156, v157) = (0u32, v20);
			'l17: loop {
				'b33: {
					v160 = v130.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v163 = (((v160 & ((!7u32)))) as i64);
					v166 = (((a1.wrapping_add(((v160 as u64))) as u64)) as *const i32).read_unaligned();
					v170 = (v163.wrapping_add((((v166 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v64)) {
						(v175, v176) = (0u32, v157);
						'l32: loop {
							'b52: {
								v178 = v170.wrapping_add(v175.wrapping_mul(64u32));
								v179 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v53 as u64) as *const u8, (v179 as u64) as *mut u8, 104);
								v181 = (cx.fp as u64).wrapping_add(57384);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v183 = (cx.fp as u64).wrapping_add(57440);
								v184 = (((v183 as u64)) as *const u32).read_unaligned();
								v190 = v182.wrapping_add(v156.wrapping_mul(v184).wrapping_add(v175).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v191 = (cx.fp as u64).wrapping_add(67840);
								i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v54, v190);
								v193 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(59904);
								i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v191, 4294967295u32);
								v197 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v197 as u64) as *const u8, (v195 as u64) as *mut u8, 248);
								v199 = (cx.fp as u64).wrapping_add(57856);
								i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v195);
								v201 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v199 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v53, v178, v205, 0u32, v156, 0u32, v175, a2);
								if ((!v207)) {
									v216 = orr_r(v176, v9);
									v219 = v216;
									break 'b52;
								} else {
									v219 = v176;
									break 'b52;
								}
							}
							v220 = bic_r(v9, v219);
							v221 = any(&v220);
							if v221 {
								v223 = v175.wrapping_add(1u32);
								if v221 {
									if ((v223 < v64)) {
										(v175, v176) = (v223, v219);
										continue 'l32;
									} else {
										v210 = v219;
										break 'b33;
									}
								} else {
									v210 = v219;
									break 'b33;
								}
							} else {
								v210 = v219;
								break 'b33;
							}
						}
					} else {
						v210 = v157;
						break 'b33;
					}
				}
				v211 = bic_r(v9, v210);
				v212 = any(&v211);
				if v212 {
					v231 = v156.wrapping_add(1u32);
					if v212 {
						if ((v231 < v62)) {
							(v156, v157) = (v231, v210);
							continue 'l17;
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
		'b19: {
			v133 = v82.wrapping_add(32u32);
			v134 = (!7u32);
			v136 = (((v133 & v134)) as i64);
			v139 = (((a1.wrapping_add(((v133 as u64))) as u64)) as *const i32).read_unaligned();
			v143 = (v136.wrapping_add((((v139 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v144 = v82.wrapping_add(40u32);
			v146 = (((v144 & v134)) as i64);
			v149 = (((a1.wrapping_add(((v144 as u64))) as u64)) as *const i32).read_unaligned();
			v153 = (v146.wrapping_add((((v149 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v62)) {
				(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat64(v47 as u64), splat64(v47 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v265 = v143.wrapping_add(v240.wrapping_mul(136u32));
						if ((v60 == 3u32)) {
							'b46: {
								v300 = v58.wrapping_add(v240);
								v301 = (cx.fp as u64).wrapping_add(13568);
								v302 = (cx.fp as u64).wrapping_add(57344);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v304 = (cx.fp as u64).wrapping_add(57384);
								v305 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v306 = (cx.fp as u64).wrapping_add(57440);
								v307 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v313 = v305.wrapping_add(v240.wrapping_mul(v307).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v314 = bsl_r(v239, splat(v313 as u32), v241);
								v315 = v313;
								v316 = (cx.fp as u64).wrapping_add(17664);
								i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v54, v315);
								v318 = (cx.fp as u64).wrapping_add(60928);
								if any(&v239) { core::ptr::copy((v318 as u64) as *const u8, (v316 as u64) as *mut u8, 88); }
								v320 = v62.wrapping_add(v300);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v322 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = v322.wrapping_add(v320.wrapping_mul(v323).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v330 = bsl_r(v239, splat(v329 as u32), v242);
								v331 = v329;
								v335 = (((base_on(&v239, (v54.wrapping_add(((v331.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v336 = (cx.fp as u64).wrapping_add(15616);
								i842b216826109740(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v316, v335);
								v338 = (cx.fp as u64).wrapping_add(80896);
								if any(&v239) { core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 64); }
								if any(&v239) { core::ptr::copy((v336 as u64) as *const u8, (v301 as u64) as *mut u8, 64); }
								v342 = (((base_on(&v239, (v336.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v343 = bsl_r(v239, splat(v342 as u32), v243);
								v344 = v265.wrapping_add(8u32);
								v345 = v342;
								v346 = (v345 == 5u32);
								if v346 {
									v350 = bsl_r(v239, splat(2u32 as u32), v244);
									v354 = v350;
									break 'b46;
								} else {
									v352 = bsl_r(v239, splat(0u32 as u32), v244);
									v354 = v352;
									break 'b46;
								}
							}
							'b67: {
								if v346 {
									v356 = bsl_r(v239, splat(v300 as u32), v245);
									v360 = v356;
									break 'b67;
								} else {
									v358 = bsl_r(v239, splat(0u32 as u32), v245);
									v360 = v358;
									break 'b67;
								}
							}
							v361 = (words2(v354)[first(&v239) & 7] as u32);
							v362 = (words2(v360)[first(&v239) & 7] as u32);
							v363 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a1, v53, v344, v301, v361, v240, v362, 0u32, a2);
							if ((!v363)) {
								v366 = orr_r(v246, v239);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v366, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						} else {
							v348 = any(&v239);
							if v348 {
								'b59: {
									v369 = (cx.fp as u64).wrapping_add(13312);
									v370 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v372 = (cx.fp as u64).wrapping_add(57384);
									v373 = (((v372 as u64)) as *const u32).read_unaligned();
									v374 = (cx.fp as u64).wrapping_add(57440);
									v375 = (((v374 as u64)) as *const u32).read_unaligned();
									v381 = v373.wrapping_add(v240.wrapping_mul(v375).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v382 = bsl_r(v239, splat(v381 as u32), v247);
									v383 = v381;
									v384 = (cx.fp as u64).wrapping_add(67840);
									i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v54, v383);
									v386 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
									v388 = (cx.fp as u64).wrapping_add(59904);
									i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v384, 4294967295u32);
									v390 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
									v392 = (cx.fp as u64).wrapping_add(57856);
									i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v388);
									v394 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									v396 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
									v398 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v396 as u64) as *const u8, (v398 as u64) as *mut u8, 64);
									core::ptr::copy((v398 as u64) as *const u8, (v369 as u64) as *mut u8, 64);
									v401 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v369 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
									v403 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v369 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v406 = (((v372 as u64)) as *const u32).read_unaligned();
									v407 = (((v374 as u64)) as *const u32).read_unaligned();
									v413 = v406.wrapping_add(v240.wrapping_mul(v407).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v414 = bsl_r(v239, splat(v413 as u32), v248);
									v415 = v413;
									v416 = (cx.fp as u64).wrapping_add(25344);
									i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v54, v415);
									v418 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v418 as u64) as *const u8, (v416 as u64) as *mut u8, 88);
									v421 = (((v416.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v423 = (((v416.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v424 = bsl_w(v239, splat64(v421 as u64), v249);
									v425 = bsl_w(v239, splat64(v423 as u64), v250);
									v426 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v52, v62, v240);
									if ((v66 > 16u32)) {
										v431 = (words2(ge64s(v425, v424))[first(&v239) & 7] != 0);
										if v431 {
											v434 = v425;
											v438 = (words2(ge64(sub64(v434, v424), splat64(262144u64 as u64)))[first(&v239) & 7] != 0);
											if v438 {
												'b91: {
													v441 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v441 as u64) as *mut u8, 0, 12);
													(((v441 as u64)) as *mut u32).write_unaligned(1u32);
													v444 = (cx.fp as u64).wrapping_add(28932);
													(((v444 as u64)) as *mut u32).write_unaligned(3u32);
													v446 = (cx.fp as u64).wrapping_add(28936);
													(((v446 as u64)) as *mut u32).write_unaligned(4u32);
													v448 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(3u32);
													v451 = (cx.fp as u64).wrapping_add(29444);
													(((v451 as u64)) as *mut u32).write_unaligned(4u32);
													v453 = (cx.fp as u64).wrapping_add(29448);
													(((v453 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v456 = (((v372 as u64)) as *const u32).read_unaligned();
													v457 = (((v374 as u64)) as *const u32).read_unaligned();
													v463 = v456.wrapping_add(v240.wrapping_mul(v457).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v464 = bsl_r(v239, splat(v463 as u32), v251);
													v465 = v463;
													v466 = (cx.fp as u64).wrapping_add(40192);
													i7246cb0978b8aa7d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a0, v240, 0u32, v66, v465);
													v468 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v468 as u64) as *const u8, (v466 as u64) as *mut u8, 88);
													v470 = (cx.fp as u64).wrapping_add(32256);
													i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v466, 4294967295u32);
													v472 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v472 as u64) as *const u8, (v470 as u64) as *mut u8, 248);
													v474 = (cx.fp as u64).wrapping_add(30208);
													i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v470);
													v476 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v476 as u64) as *const u8, (v474 as u64) as *mut u8, 64);
													v478 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v474 as u64) as *const u8, (v478 as u64) as *mut u8, 64);
													v480 = (((v478 as u64)) as *const u32).read_unaligned();
													if ((v480 == 0u32)) {
														v504 = bsl_w(v239, splat64(0u64 as u64), v252);
														v514 = v504;
														break 'b91;
													} else {
														v506 = (cx.fp as u64).wrapping_add(57392);
														v507 = (((v506 as u64)) as *const u64).read_unaligned();
														v508 = (cx.fp as u64).wrapping_add(57400);
														v509 = (((v508 as u64)) as *const u64).read_unaligned();
														v512 = bsl_w(v239, splat64(8u64.wrapping_mul(v507.wrapping_add(v509)) as u64), v252);
														v514 = v512;
														break 'b91;
													}
												}
												'b105: {
													v515 = bsl_w(v239, v514, v253);
													v516 = add64(v515, splat64(128u64 as u64));
													v517 = (v426 != 0u32);
													if v517 {
														v519 = ib25502631899919f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a0, v240, v66);
														v520 = bsl_r(v239, splat(if v519 { u32::MAX } else { 0 }), splat(if v517 { u32::MAX } else { 0 }));
														v523 = v520;
														break 'b105;
													} else {
														v523 = splat(if v517 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v348 {
														(v525, v526, v527, v528, v529, v530, v531) = (v239, 0u32, v254, v255, v256, v516, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v532 = (v526 > 0u32);
																if v532 {
																	v544 = bsl_r(v525, splat(if ((v426 == 0u32)) { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																	v547 = v544;
																	break 'b118;
																} else {
																	v547 = splat(if v532 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v548 = v547;
																v549 = bic_r(v525, v548);
																v550 = (v526 == 1u32);
																if v550 {
																	v553 = bsl_r(v549, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 }), splat(if v550 { u32::MAX } else { 0 }));
																	v556 = v553;
																	break 'b125;
																} else {
																	v556 = splat(if v550 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v559 = orr_r(v547, and_r(v556, v523));
																v560 = and_r(v525, v559);
																v561 = bic_r(v525, v560);
																v562 = bic_r(v561, v246);
																v563 = any(&v562);
																if v563 {
																	'b136: {
																		v566 = ((v526 as u64)).wrapping_mul(4u64);
																		v568 = (((v441.wrapping_add(v566) as u64)) as *const u32).read_unaligned();
																		if v563 {
																			v620 = v448.wrapping_add(v566);
																			v621 = (((v620 as u64)) as *const u32).read_unaligned();
																			if ((v568 < v621)) {
																				(v579, v580, v581, v582, v583, v584) = (v562, v568, v527, v528, v529, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v579) { core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104); }
																						v586 = (((base_on(&v579, (v372 as u64)) as u64)) as *const u32).read_unaligned();
																						v587 = (((base_on(&v579, (v374 as u64)) as u64)) as *const u32).read_unaligned();
																						v593 = v586.wrapping_add(v240.wrapping_mul(v587).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v580).wrapping_mul(128u32));
																						v594 = bsl_r(v579, splat(v593 as u32), v581);
																						v595 = v593;
																						v596 = (cx.fp as u64).wrapping_add(54016);
																						i7246cb0978b8aa7d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, a0, v240, v580, v66, v595);
																						if any(&v579) { core::ptr::copy((v468 as u64) as *const u8, (v596 as u64) as *mut u8, 88); }
																						v599 = (cx.fp as u64).wrapping_add(46080);
																						i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, v596, 4294967295u32);
																						if any(&v579) { core::ptr::copy((v472 as u64) as *const u8, (v599 as u64) as *mut u8, 248); }
																						v602 = (cx.fp as u64).wrapping_add(44032);
																						i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, v599);
																						if any(&v579) { core::ptr::copy((v476 as u64) as *const u8, (v602 as u64) as *mut u8, 64); }
																						if any(&v579) { core::ptr::copy((v602 as u64) as *const u8, (v478 as u64) as *mut u8, 64); }
																						v606 = (((base_on(&v579, (v478 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v606 == 0u32)) {
																							v627 = bsl_w(v579, splat64(0u64 as u64), v582);
																							v637 = v627;
																							break 'b146;
																						} else {
																							v629 = (cx.fp as u64).wrapping_add(57392);
																							v630 = (((base_on(&v579, (v629 as u64)) as u64)) as *const u64).read_unaligned();
																							v631 = (cx.fp as u64).wrapping_add(57400);
																							v632 = (((base_on(&v579, (v631 as u64)) as u64)) as *const u64).read_unaligned();
																							v635 = bsl_w(v579, splat64(8u64.wrapping_mul(v630.wrapping_add(v632)) as u64), v582);
																							v637 = v635;
																							break 'b146;
																						}
																					}
																					v638 = bsl_w(v579, v637, v583);
																					v641 = bsl_w(v579, add64(v584, add64(v638, splat64(128u64 as u64))), v584);
																					v642 = bic_r(v579, v246);
																					v643 = any(&v642);
																					if v643 {
																						v645 = v580.wrapping_add(1u32);
																						if v643 {
																							v648 = (((v620 as u64)) as *const u32).read_unaligned();
																							if ((v645 < v648)) {
																								(v579, v580, v581, v582, v583, v584) = (v642, v645, v594, v637, v638, v641);
																								continue 'l139;
																							} else {
																								(v609, v610, v611, v612) = (v641, v594, v637, v638);
																								break 'b136;
																							}
																						} else {
																							(v609, v610, v611, v612) = (v641, v594, v637, v638);
																							break 'b136;
																						}
																					} else {
																						(v609, v610, v611, v612) = (v641, v594, v637, v638);
																						break 'b136;
																					}
																				}
																			} else {
																				(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																				break 'b136;
																			}
																		} else {
																			(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																			break 'b136;
																		}
																	}
																	v613 = bic_r(v562, v246);
																	v615 = lt64(v609, v530);
																	v616 = and_r(v613, v615);
																	v617 = bsl_w(v616, v609, v530);
																	v618 = bsl_r(v616, splat(v526 as u32), v531);
																	(v571, v572, v573, v574, v575) = (v610, v611, v612, v617, v618);
																	break 'b133;
																} else {
																	(v571, v572, v573, v574, v575) = (v527, v528, v529, v530, v531);
																	break 'b133;
																}
															}
															v576 = bic_r(v525, v246);
															v577 = any(&v576);
															if v577 {
																v654 = v526.wrapping_add(1u32);
																if v577 {
																	if ((v654 < 3u32)) {
																		(v525, v526, v527, v528, v529, v530, v531) = (v576, v654, v571, v572, v573, v574, v575);
																		continue 'l112;
																	} else {
																		(v534, v535, v536, v537) = (v575, v571, v572, v573);
																		break 'b113;
																	}
																} else {
																	(v534, v535, v536, v537) = (v575, v571, v572, v573);
																	break 'b113;
																}
															} else {
																(v534, v535, v536, v537) = (v575, v571, v572, v573);
																break 'b113;
															}
														}
													} else {
														(v534, v535, v536, v537) = (splat(3u32 as u32), v254, v255, v256);
														break 'b113;
													}
												}
												v538 = bic_r(v239, v246);
												v539 = any(&v538);
												if v539 {
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v663 = (((v372 as u64)) as *const u32).read_unaligned();
													v664 = (((v374 as u64)) as *const u32).read_unaligned();
													v670 = v663.wrapping_add(v240.wrapping_mul(v664).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v671 = bsl_r(v538, splat(v670 as u32), v257);
													v672 = v670;
													v676 = (((v54.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v534, splat(3u32 as u32));
													v679 = ceq_r(v534, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v686 = and_r(v538, v685);
													v687 = any(&v686);
													if v687 {
														'b126: {
															v690 = (cx.fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v441 as u64), mul64(cat_w(v534, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
															v696 = (((v372 as u64)) as *const u32).read_unaligned();
															v697 = (((v374 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(splat(v240.wrapping_mul(v697).wrapping_add(0u32).wrapping_mul(6u32) as u32), v694), splat(128u32 as u32))), v258);
															v705 = (words2(v704)[first(&v686) & 7] as u32);
															i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v54, v705);
															core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
															i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v384, 4294967295u32);
															core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
															i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v388);
															core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
															core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
															v713 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v396 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (cx.fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v259);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v719, v534), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
																v727 = (((v372 as u64)) as *const u32).read_unaligned();
																v728 = (((v374 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(splat(v240.wrapping_mul(v728).wrapping_add(0u32).wrapping_mul(6u32) as u32), v725), splat(128u32 as u32))), v260);
																v736 = (words2(v735)[first(&v719) & 7] as u32);
																i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v54, v736);
																core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
																i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v384, 4294967295u32);
																core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
																i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v388);
																core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
																core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
																v744 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v396 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b126;
															} else {
																(v749, v750) = (v720, v260);
																break 'b126;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 7] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words2(cne_r(v534, splat(1u32 as u32)))[first(&v686) & 7] != 0);
														v754 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v690, v716, v753);
														v755 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v369, v369, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v261));
															v762 = (words2(v761)[first(&v686) & 7] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v534, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v262));
															v770 = (words2(v769)[first(&v686) & 7] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v263);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v441 as u64))), ix_on(v719, v534), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words2(v777)[first(&v686) & 7] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, v763, v771, v773, v779, v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v761, v769, v777);
															break 'b59;
														} else {
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v261, v262, v263);
															break 'b59;
														}
													} else {
														(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v258, v259, v260, v261, v262, v263);
														break 'b59;
													}
												} else {
													(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v257, v258, v259, v260, v261, v262, v263);
													break 'b59;
												}
											} else {
												(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
												break 'b59;
											}
										} else {
											(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
											break 'b59;
										}
									} else {
										(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
										break 'b59;
									}
								}
								v502 = any(&v484);
								if v502 {
									(((a1.wrapping_add(((v265.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v485)[last(&v484)] as u32));
									(((a1.wrapping_add(((v265.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v486)[last(&v484)] as u32));
									v790 = v265.wrapping_add(8u32);
									v791 = (words2(v487)[first(&v484) & 7] as u32);
									v792 = i019d278870134bf8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v484, a1, v53, v790, v401, 0u32, v240, v791, 0u32, a2);
									v794 = ceq_r(v792, R([vdupq_n_u32(0); 2]));
									v795 = and_r(v484, v794);
									v796 = orr_r(v246, v795);
									v797 = bic_r(v484, v796);
									v798 = any(&v797);
									if v798 {
										'b100: {
											v801 = cne_r(v485, splat(0u32 as u32));
											v802 = v801;
											v803 = and_r(v797, v802);
											v804 = any(&v803);
											if v804 {
												v807 = v265.wrapping_add(72u32);
												v808 = (words2(v488)[first(&v803) & 7] as u32);
												v809 = i019d278870134bf8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v803, a1, v53, v807, v403, 0u32, v240, v808, 0u32, a2);
												v811 = bsl_r(v803, ceq_r(v809, R([vdupq_n_u32(0); 2])), v801);
												v814 = v811;
												break 'b100;
											} else {
												v814 = v801;
												break 'b100;
											}
										}
										v815 = v814;
										v816 = and_r(v797, v815);
										v817 = orr_r(v796, v816);
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v817, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									} else {
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v796, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									}
								} else {
									(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
									break 'b49;
								}
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						}
					}
					v297 = bic_r(v239, v274);
					v298 = any(&v297);
					if v298 {
						v819 = v240.wrapping_add(1u32);
						if v298 {
							if ((v819 < v62)) {
								(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v297, v819, v275, v276, v277, v278, v279, v274, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296);
								continue 'l18;
							} else {
								v268 = v274;
								break 'b19;
							}
						} else {
							v268 = v274;
							break 'b19;
						}
					} else {
						v268 = v274;
						break 'b19;
					}
				}
			} else {
				v268 = v20;
				break 'b19;
			}
		}
		v269 = bic_r(v9, v268);
		v270 = any(&v269);
		if v270 {
			if v270 {
				if v76 {
					(v829, v830, v831, v832, v833, v834) = (v269, 0u32, splat(v19 as u32), v268, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v836 = v153.wrapping_add(v830.wrapping_mul(200u32));
							v837 = v836.wrapping_add(8u32);
							v838 = (cx.fp as u64).wrapping_add(57344);
							if any(&v829) { core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104); }
							v840 = (cx.fp as u64).wrapping_add(57392);
							v841 = (((base_on(&v829, (v840 as u64)) as u64)) as *const u32).read_unaligned();
							v842 = 2u32.wrapping_mul(v830);
							v845 = v841.wrapping_add(v842.wrapping_add(0u32).wrapping_mul(128u32));
							v846 = bsl_r(v829, splat(v845 as u32), v831);
							v847 = v845;
							v848 = (cx.fp as u64).wrapping_add(67840);
							i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v847);
							v850 = (cx.fp as u64).wrapping_add(76288);
							if any(&v829) { core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88); }
							v852 = (cx.fp as u64).wrapping_add(59904);
							i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
							v854 = (cx.fp as u64).wrapping_add(88064);
							if any(&v829) { core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248); }
							v856 = (cx.fp as u64).wrapping_add(57856);
							i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
							v858 = (cx.fp as u64).wrapping_add(85504);
							if any(&v829) { core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64); }
							v860 = (cx.fp as u64).wrapping_add(70656);
							if any(&v829) { core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64); }
							v862 = (cx.fp as u64).wrapping_add(13312);
							if any(&v829) { core::ptr::copy((v860 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v864 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v837, v862, 1u32, v830, 0u32, 0u32, a2);
							if ((!v864)) {
								v871 = orr_r(v832, v829);
								(v875, v876, v877) = (v871, v833, v834);
								break 'b86;
							} else {
								v873 = any(&v829);
								if v873 {
									v881 = v836.wrapping_add(72u32);
									core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
									v883 = (((v840 as u64)) as *const u32).read_unaligned();
									v886 = v883.wrapping_add(v842.wrapping_add(1u32).wrapping_mul(128u32));
									v887 = bsl_r(v829, splat(v886 as u32), v833);
									v888 = v886;
									i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v888);
									core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
									i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
									core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
									i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
									core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
									core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
									v896 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v860 as u64) as *const u8, (v896 as u64) as *mut u8, 64);
									v898 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v881, v896, 1u32, v830, 1u32, 0u32, a2);
									if ((!v898)) {
										v902 = orr_r(v832, v829);
										(v875, v876, v877) = (v902, v887, v834);
										break 'b86;
									} else {
										if v873 {
											v905 = v836.wrapping_add(136u32);
											v907 = v62.wrapping_add(v68).wrapping_add(v830);
											core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
											v909 = (cx.fp as u64).wrapping_add(57384);
											v910 = (((v909 as u64)) as *const u32).read_unaligned();
											v911 = (cx.fp as u64).wrapping_add(57440);
											v912 = (((v911 as u64)) as *const u32).read_unaligned();
											v918 = v910.wrapping_add(v907.wrapping_mul(v912).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v919 = bsl_r(v829, splat(v918 as u32), v834);
											v920 = v918;
											i12fa3cc0278c6077(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v920);
											core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
											i14e3f6a6d7c685a2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
											core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
											i4a36384988ee532a(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
											core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
											core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
											v928 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v860 as u64) as *const u8, (v928 as u64) as *mut u8, 64);
											v930 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v905, v928, 0u32, v907, 0u32, 0u32, a2);
											if ((!v930)) {
												v934 = orr_r(v832, v829);
												(v875, v876, v877) = (v934, v887, v919);
												break 'b86;
											} else {
												(v875, v876, v877) = (v832, v887, v919);
												break 'b86;
											}
										} else {
											(v875, v876, v877) = (v832, v887, v834);
											break 'b86;
										}
									}
								} else {
									(v875, v876, v877) = (v832, v833, v834);
									break 'b86;
								}
							}
						}
						v878 = bic_r(v829, v875);
						v879 = any(&v878);
						if v879 {
							v937 = v830.wrapping_add(1u32);
							if v879 {
								if ((v937 < v58)) {
									(v829, v830, v831, v832, v833, v834) = (v878, v937, v846, v875, v876, v877);
									continue 'l62;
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
}

/// `merge_rowsout_inner`, called.
pub(super) unsafe fn ic2715e9c908834b2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v166: u32;
	let mut v167: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v180: u64;
	let mut v185: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v194: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v195: u32;
	let mut v214: u64;
	let mut v216: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(105984);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v56, v70, v73, false);
					v111 = (cx.fp as u64).wrapping_add(108544);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v118 = (cx.fp as u64).wrapping_add(33280);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v56, v120);
					v122 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v121, v117);
					v124 = (cx.fp as u64).wrapping_add(92160);
					core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
					core::ptr::copy((v122 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v127 = (((v119 as u64)) as *const u32).read_unaligned();
					v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v56, v127);
					v129 = (cx.fp as u64).wrapping_add(37632);
					v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v56, v131);
					v133 = (cx.fp as u64).wrapping_add(89088);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v135 = (((v133 as u64)) as *const u64).read_unaligned();
					v137 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v138 = (cx.fp as u64).wrapping_add(40960);
					if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v132, v108, v137);
					v140 = (cx.fp as u64).wrapping_add(114688);
					core::ptr::copy((v140 as u64) as *const u8, (v138 as u64) as *mut u8, 104);
					core::ptr::copy((v138 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v144 = (((v133 as u64)) as *const u64).read_unaligned();
					v146 = (((v144.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v148 = clt_r(v96, splat(v146 as u32));
					v149 = and_r(v105, v148);
					v150 = any(&v149);
					if v150 {
						i9ff0324ec9027cbc(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v149, v108, v118, v96);
						ib217b7ae9bb88236(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v149, v108, v118, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v157 = (cx.fp as u64).wrapping_add(44288);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v108);
					v159 = (cx.fp as u64).wrapping_add(104448);
					core::ptr::copy((v159 as u64) as *const u8, (v157 as u64) as *mut u8, 216);
					v161 = (((v157 as u64)) as *const u32).read_unaligned();
					v162 = (cx.fp as u64).wrapping_add(51200);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v108);
					core::ptr::copy((v159 as u64) as *const u8, (v162 as u64) as *mut u8, 216);
					v166 = (((v162.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v167 = v161.wrapping_add(v166);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v169 = (((v133 as u64)) as *const u64).read_unaligned();
					v171 = (((v169.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v174 = clt_r(v96, splat(v167.wrapping_mul(v171) as u32));
					v175 = and_r(v105, v174);
					v176 = any(&v175);
					if v176 {
						v178 = (cx.fp as u64).wrapping_add(58112);
						i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v175, v108, v128);
						v180 = (cx.fp as u64).wrapping_add(125952);
						core::ptr::copy((v180 as u64) as *const u8, (v178 as u64) as *mut u8, 472);
						ibe12c5ea0176014b(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v175, v128, v129, v178, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v185 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v187 = (((v133 as u64)) as *const u64).read_unaligned();
					v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v192 = v189.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v106 {
						if ((1u32 < v192)) {
							v194 = 1u32;
							'l21: loop {
								v195 = v194.wrapping_mul(2u32);
								if v106 {
									if ((v195 < v192)) {
										v194 = v195;
										continue 'l21;
									} else {
										v197 = v195;
										break 'b20;
									}
								} else {
									v197 = v195;
									break 'b20;
								}
							}
						} else {
							v197 = 1u32;
							break 'b20;
						}
					} else {
						v197 = 1u32;
						break 'b20;
					}
				}
				v200 = clt_r(v96, splat(v185.wrapping_mul(v197) as u32));
				v201 = and_r(v105, v200);
				v202 = any(&v201);
				if v202 {
					v214 = (cx.fp as u64).wrapping_add(73216);
					i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v201, v108, v128);
					v216 = (cx.fp as u64).wrapping_add(125952);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					id8b5cbeb402765d5(Cx { fp: cx.fp.wrapping_add(89088), ..cx }, v201, v108, v128, v214, v96);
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

/// `clif_col_at`, called.
pub(super) unsafe fn ic289ab779ac8d4e9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `src_get`, called.
pub(super) unsafe fn ic2a38f7d99dfc3c6(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v64: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = iad635f823241ca11(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((cx.fp as u64).wrapping_add(7680), 80);
				v26 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v64 = (cx.fp as u64).wrapping_add(7168);
				v27 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v28 = fla((cx.fp as u64).wrapping_add(10240), 80);
				i623baaf2f4a2ea62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, a1, v64, v27);
				v30 = fla((cx.fp as u64).wrapping_add(29184), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r))));
					v45 = i525730ff09ace638(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v43, v44);
					v46 = fla((cx.fp as u64).wrapping_add(19712), 80);
					i20e84aa10109a482(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v45);
					v48 = fla((cx.fp as u64).wrapping_add(31744), 80);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v35, 80);
					v50 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, v46, v44, a2);
					v53 = v50;
					break 'b9;
				} else {
					v53 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v54 = any(&v36);
				if v54 {
					v56 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r))));
					v57 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v25, v56, a2);
					v58 = bsl_w(v36, v57, v53);
					v61 = v58;
					break 'b12;
				} else {
					v61 = v53;
					break 'b12;
				}
			}
			v62 = bsl_w(v22, v61, v21);
			v40 = v62;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `ukl_stc_window`, called.
pub(super) unsafe fn ic3092915afdacaf5(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32) {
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
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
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

/// `fx_checked_here`, called.
pub(super) unsafe fn ic339e510d777975b(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ldg_u32_o(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

