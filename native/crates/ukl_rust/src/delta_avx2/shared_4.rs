//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c2d00bad50122b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v20: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v236: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v238: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: bool;
	let mut v61: bool;
	let mut v47: u32;
	let mut v79: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v240: u64;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v242: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v107: u64;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v198: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v204: R<1>;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v230: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v21 = (0u32 < a1);
		if v21 {
			v23 = 0u32;
			'l3: loop {
				v24 = fla((fp as u64).wrapping_add(18944), 4);
				v25 = (v23 as u64);
				v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
				v28 = fla((fp as u64).wrapping_add(19200), 4);
				ife8145857c70c66c(cx, fp.wrapping_add(19968), v3, v27, a2);
				v30 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(23552), &v3, 8);
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v33 = fla((fp as u64).wrapping_add(1536), 4);
				v34 = v25.wrapping_mul(4u64);
				v236 = v34.wrapping_shl(5u64 as u32);
				v35 = add64(v33, splat64(v236 as u64));
				v36 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let v = v36; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v38 = fla((fp as u64).wrapping_add(9984), 4);
				v238 = v34.wrapping_shl(5u64 as u32);
				v39 = add64(v38, splat64(v238 as u64));
				v40 = fla((fp as u64).wrapping_add(19072), 4);
				v41 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(8 * r))));
				{ let v = v41; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v238 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v238 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v43 = any(&v3);
				if v43 {
					v47 = v23.wrapping_add(1u32);
					if v43 {
						if ((v47 < a1)) {
							v23 = v47;
							continue 'l3;
						} else {
							(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v61 = any(&v55);
			if v61 {
				if v21 {
					(v63, v64, v65) = (v55, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v66 = fla((fp as u64).wrapping_add(1536), 4);
							v67 = (v64 as u64);
							v68 = v67.wrapping_mul(4u64);
							v240 = v68.wrapping_shl(5u64 as u32);
							v69 = add64(v66, splat64(v240 as u64));
							v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
							v71 = fla((fp as u64).wrapping_add(9984), 4);
							v242 = v68.wrapping_shl(5u64 as u32);
							v73 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v242 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
							v74 = clt_r(v70, v73);
							v75 = v74;
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								'b32: {
									v93 = ceq_r(v65, splat(4294967295u32 as u32));
									v94 = v93;
									v95 = bic_r(v76, v94);
									v96 = any(&v95);
									if v96 {
										v107 = a0.wrapping_add(v67.wrapping_mul(80u64));
										v108 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
										v109 = cat_w(v65, R([vdupq_n_u32(0); 1]));
										v111 = add64(splat64(a0 as u64), mul64(v109, splat64(80u64 as u64)));
										v112 = mul64(v109, splat64(4u64 as u64));
										v114 = lda_u32(add64(v66, shl64(v112, (5u64 as u32) % 64)), v95);
										v115 = i895752320d7c431f(cx, fp.wrapping_add(19968), v95, splat64(v107 as u64), v108, v111, v114);
										v116 = bsl_r(v95, v115, v93);
										v119 = v116;
										break 'b32;
									} else {
										v119 = v93;
										break 'b32;
									}
								}
								v120 = bsl_r(v76, v119, v74);
								v99 = v120;
								break 'b26;
							} else {
								v99 = v74;
								break 'b26;
							}
						}
						v100 = v99;
						v101 = and_r(v63, v100);
						v102 = bsl_r(v101, splat(v64 as u32), v65);
						v103 = bic_r(v63, v56);
						v104 = any(&v103);
						if v104 {
							v122 = v64.wrapping_add(1u32);
							if v104 {
								if ((v122 < a1)) {
									(v63, v64, v65) = (v103, v122, v102);
									continue 'l16;
								} else {
									v79 = v102;
									break 'b13;
								}
							} else {
								v79 = v102;
								break 'b13;
							}
						} else {
							v79 = v102;
							break 'b13;
						}
					}
				} else {
					v79 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v80 = bic_r(v55, v56);
			v82 = ceq_r(v79, splat(4294967295u32 as u32));
			v83 = and_r(v80, v82);
			v84 = bsl_r(v83, v57, v58);
			v85 = orr_r(v56, v83);
			v86 = bic_r(v80, v85);
			v87 = any(&v86);
			if v87 {
				'b29: {
					v130 = fla((fp as u64).wrapping_add(1536), 4);
					v131 = cat_w(v79, R([vdupq_n_u32(0); 1]));
					v132 = mul64(v131, splat64(4u64 as u64));
					v133 = add64(v130, shl64(v132, (5u64 as u32) % 64));
					v134 = lda_u32(v133, v86);
					{ let v = add_r(v134, splat(1u32 as u32)); sta_u32(v133, v86, v); }
					v138 = add64(splat64(a0 as u64), mul64(v131, splat64(80u64 as u64)));
					v140 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v86, v79), 80), R([vdupq_n_u32(0); 1]));
					v141 = v140;
					v142 = and_r(v86, v141);
					v143 = any(&v142);
					if v143 {
						'b35: {
							v152 = fla((fp as u64).wrapping_add(19968), 80);
							cpy(at((fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v79, 80), &v142, 80);
							v154 = fla((fp as u64).wrapping_add(20028), 80);
							v155 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v157 = ceq_r(v155, splat(4294967295u32 as u32));
							v158 = and_r(v142, v157);
							v159 = bic_r(v142, v157);
							v160 = bsl_w(v158, splat64((0i64 as i64) as u64), v59);
							v161 = any(&v159);
							if v161 {
								v173 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v174 = i151aedc7069fe6e7(cx, fp.wrapping_add(23552), v159, v152, v134, v173);
								v175 = bsl_w(v159, v174, v160);
								v178 = v175;
								break 'b35;
							} else {
								v178 = v160;
								break 'b35;
							}
						}
						v179 = bsl_w(v142, v178, v60);
						v181 = bsl_r(v142, ne64(v179, a2), v140);
						(v164, v165, v166) = (v181, v178, v179);
						break 'b29;
					} else {
						(v164, v165, v166) = (v140, v59, v60);
						break 'b29;
					}
				}
				v167 = v164;
				v168 = and_r(v86, v167);
				v169 = bic_r(v86, v168);
				v170 = bic_r(v169, v85);
				v171 = any(&v170);
				if v171 {
					v183 = ibaa51ecf11b9adee(cx, fp.wrapping_add(19968), v170, a0, v79, a2, v134);
					v184 = v183;
					v185 = and_r(v170, v184);
					v186 = orr_r(v168, v185);
					v187 = bic_r(v170, v186);
					v188 = bic_r(v187, v85);
					v189 = any(&v188);
					if v189 {
						'b47: {
							if ((a3 != 0u64)) {
								(v200, v201) = (v188, 0u32);
								'l46: loop {
									'b52: {
										v202 = any(&v200);
										if v202 {
											v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v79), 80);
											v218 = clt_r(splat(v201 as u32), v216);
											v219 = and_r(v200, v218);
											v220 = any(&v219);
											if v220 {
												v223 = add_r(splat(a4 as u32), v57);
												v224 = i151aedc7069fe6e7(cx, fp.wrapping_add(19968), v219, v138, v134, splat(v201 as u32));
												i5226601468a40f67(cx, fp.wrapping_add(19968), v219, a3, v223, splat(v201 as u32), v224);
												v226 = bic_r(v219, v85);
												v227 = any(&v226);
												if v227 {
													v230 = v201.wrapping_add(1u32);
													(v200, v201) = (v226, v230);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v204 = add_r(splat(a4 as u32), v57);
									v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v207 = mul_r(splat(4u32 as u32), v204);
									{ let i = words1(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i93d0d760e90a5f7f(cx, fp.wrapping_add(21504), v188, a3, v204, splat(a5 as u32));
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v198 = bsl_r(v188, add_r(v57, splat(1u32 as u32)), v57);
						(v146, v147, v148) = (v198, v165, v166);
						break 'b23;
					} else {
						(v146, v147, v148) = (v57, v165, v166);
						break 'b23;
					}
				} else {
					(v146, v147, v148) = (v57, v165, v166);
					break 'b23;
				}
			} else {
				(v146, v147, v148) = (v57, v59, v60);
				break 'b23;
			}
		}
		v149 = bic_r(v55, v85);
		v150 = any(&v149);
		if v150 {
			(v55, v56, v57, v58, v59, v60) = (v149, v85, v146, v84, v147, v148);
			continue 'l4;
		} else {
			return v84;
		}
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c35d9ee70e97332(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c5304929436ab1c(cx: Cx) {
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
	i9171b29d02a98b76(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c6b152d459d9497(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = id8df326d953993b2(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c7473240790f9b7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14080);
		ic274448fc5f9cce2(cx, fp.wrapping_add(25600), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v15 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i66e97e4abdc83e73(cx, fp.wrapping_add(25600), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(25600), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i66e97e4abdc83e73(cx, fp.wrapping_add(25600), v2, a0, v27);
		v29 = (fp as u64).wrapping_add(25600);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cb7470076ec7635(cx: Cx) {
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
	i11c38732a5ebedc8(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ce4aaf06ea77744(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v60: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<1>;
	let mut v168: u32;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v282: u64;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v293: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v299: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v318: u64;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v327: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v268: u32;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v435: u32;
	let mut v439: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v355: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v433: R<1>;
	let mut v387: u64;
	let mut v389: u64;
	let mut v391: u64;
	let mut v392: u64;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(33280), v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i9fe067fbecc18c0b(cx, fp.wrapping_add(33280), v17, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = i3e2f36f8174a147d(cx, fp.wrapping_add(33280), v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v17, v123);
			v125 = bic_r(v17, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v125, v76, v129);
				v132 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v125, v76, v132);
				v135 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v125, v76, v135);
				v138 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v139 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v125, v76, v138);
				v141 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v125, v76, v141);
				v144 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v125, v76, v144);
				v146 = v142.wrapping_add(324u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v116), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v125, v151), 1);
				v157 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v158 = and_r(v125, v157);
				v159 = orr_r(v124, v158);
				v160 = bic_r(v125, v159);
				v161 = any(&v160);
				if v161 {
					'b16: {
						v164 = (((v93 as u64)) as *const u32).read_unaligned();
						v166 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = i2751ed49ccda0491(cx, fp.wrapping_add(33280), v160, v130, v139, v142, v116, v164);
						v168 = (((v146 as u64)) as *const u32).read_unaligned();
						v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v116), splat(0u32 as u32))));
						v175 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v172), 1);
						v176 = iea754ffa438d9f03(cx, fp.wrapping_add(33280), v160, v130, v175, v164);
						v178 = (((v145.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v179 = v178.wrapping_sub(1u32);
						v180 = (fp as u64).wrapping_add(22784);
						v182 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v183 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v160, v76, v182);
						v185 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v186 = i66e97e4abdc83e73(cx, fp.wrapping_add(33280), v160, v76, v185);
						v187 = (fp as u64).wrapping_add(24320);
						i084f30362d0bc79a(cx, fp.wrapping_add(33280), v160, v90, v183, v186, 5u32, v166, 2u32);
						v189 = (fp as u64).wrapping_add(36352);
						core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 48);
						core::ptr::copy((v187 as u64) as *const u8, (v180 as u64) as *mut u8, 48);
						v193 = (((v187.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v194 = (((v146 as u64)) as *const u32).read_unaligned();
						v198 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v194 as u32), v116), splat(2u32 as u32))));
						v201 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v198), 1);
						v202 = v201;
						v203 = i7ec8012f38074711(cx, fp.wrapping_add(33280), v160, v130, v139, v142, v116, v164);
						v204 = cne_r(v203, splat(4294967295u32 as u32));
						v205 = ic76e54c94fac97ba(cx, fp.wrapping_add(33280), v160, v130, v139, v142, v116, v164, v166);
						v206 = i5be563a345421910(cx, fp.wrapping_add(33280), v160, v76, v130, v133, v136, v139, v180, v142, v116, v176, v205);
						v207 = and_r(v206, splat(v179 as u32));
						if v161 {
							if ((0u32 <= v179)) {
								(v210, v211, v212, v213, v214, v215) = (v160, v207, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49, 0u32);
								'l17: loop {
									'b24: {
										v216 = v145.wrapping_add(384u64);
										v217 = mul_r(splat(16u32 as u32), v211);
										v219 = add64(splat64(v216 as u64), cat_w(v217, R([vdupq_n_u32(0); 1])));
										v220 = { let a = at(0u64.wrapping_add((v216 as u64)), v217, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v210); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v221 = bsl_r(v210, v220, v212);
										v223 = ceq_r(v221, splat(0u32 as u32));
										v224 = and_r(v210, v223);
										v225 = any(&v224);
										if v225 {
											v236 = { let a = at(0u64.wrapping_add((v216 as u64)), v217, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v116, splat(1u32 as u32))); let b = bits(&v224); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v237 = bsl_r(v224, v236, v221);
											v240 = v237;
											break 'b24;
										} else {
											v240 = v221;
											break 'b24;
										}
									}
									'b30: {
										v242 = ceq_r(v240, splat(0u32 as u32));
										v243 = and_r(v210, v242);
										v244 = bsl_r(v243, splat(if true { u32::MAX } else { 0 }), v213);
										v245 = orr_r(v214, v243);
										v246 = bic_r(v210, v245);
										v247 = bic_r(v246, v159);
										v248 = any(&v247);
										if v248 {
											v251 = i57f187f3cfbcab54(cx, fp.wrapping_add(33280), v247, v76, v130, v133, v136, v139, v180, v142, v116, v176, v205, sub_r(v240, splat(1u32 as u32)), v164, v166);
											v252 = v251;
											v253 = and_r(v247, v252);
											v254 = orr_r(v245, v253);
											v255 = bic_r(v247, v254);
											v256 = bic_r(v255, v159);
											v259 = bsl_r(v256, and_r(add_r(v211, splat(1u32 as u32)), splat(v179 as u32)), v211);
											(v262, v263) = (v254, v259);
											break 'b30;
										} else {
											(v262, v263) = (v245, v211);
											break 'b30;
										}
									}
									v264 = bic_r(v210, v262);
									v265 = bic_r(v264, v159);
									v266 = any(&v265);
									if v266 {
										v268 = v215.wrapping_add(1u32);
										if v266 {
											if ((v268 <= v179)) {
												(v210, v211, v212, v213, v214, v215) = (v265, v263, v221, v244, v262, v268);
												continue 'l17;
											} else {
												(v227, v228) = (v263, v244);
												break 'b16;
											}
										} else {
											(v227, v228) = (v263, v244);
											break 'b16;
										}
									} else {
										(v227, v228) = (v263, v244);
										break 'b16;
									}
								}
							} else {
								(v227, v228) = (v207, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v227, v228) = (v207, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v161 {
						'b25: {
							v276 = v204;
							v277 = and_r(v160, v276);
							v278 = bic_r(v160, v276);
							v279 = any(&v277);
							if v279 {
								v282 = v145.wrapping_add(384u64);
								v285 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v227), splat(1u32 as u32)));
								v287 = add64(splat64(v282 as u64), cat_w(v285, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v282 as u64)), v285, 1); let xs = words1(v202); let ys = [0; 8]; let b = bits(&v277); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v292 = v228;
								break 'b25;
							} else {
								v292 = splat(if v60 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b33: {
							v293 = any(&v278);
							if v293 {
								'b36: {
									v295 = and_r(v205, splat(2147483647u32 as u32));
									v297 = add_r(splat(v166.wrapping_mul(8u32) as u32), v295);
									v299 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v302 = add_r(add_r(splat(v299 as u32), mul_r(splat(128u32 as u32), v297)), splat(8u32 as u32));
									v305 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v278, v302), 1);
									v306 = cne_r(v305, splat(0u32 as u32));
									v307 = v306;
									v308 = and_r(v278, v307);
									v309 = any(&v308);
									if v309 {
										v318 = v145.wrapping_add(384u64);
										v321 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v227), splat(2u32 as u32)));
										v323 = add64(splat64(v318 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
										v324 = i0c02f53c74524d67(cx, fp.wrapping_add(33280), v308, v76, v130, v139, v180, v142, v116);
										{ let a = at(0u64.wrapping_add((v318 as u64)), v321, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v324)))); let ys = [0; 8]; let b = bits(&v308); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								v331 = ceq_r(v228, R([vdupq_n_u32(0); 1]));
								v332 = and_r(v278, v331);
								v333 = bic_r(v278, v331);
								v334 = bsl_r(v332, splat(if false { u32::MAX } else { 0 }), v292);
								v335 = any(&v333);
								if v335 {
									'b49: {
										v339 = and_r(v306, splat(if ((v193 != 0u32)) { u32::MAX } else { 0 }));
										v340 = and_r(v333, v339);
										v341 = bic_r(v333, v339);
										v342 = any(&v340);
										if v342 {
											'b50: {
												v345 = fla((fp as u64).wrapping_add(27904), 128);
												v346 = i1eb969479aa3568f(cx, fp.wrapping_add(33280), v340, v76, v130, v133, v136, v139, v180, v142, v116, v176, v345);
												v347 = ibe571382e8af2231(cx, fp.wrapping_add(33280), v340, v76, v139, v180, v295, v345, v346);
												v348 = cne_r(v167, splat(4294967295u32 as u32));
												v349 = v348;
												v350 = and_r(v340, v349);
												v351 = any(&v350);
												if v351 {
													v357 = i21d95e48fb404d00(cx, fp.wrapping_add(33280), v350, v76, v130, v133, v136, v139, v180, v142, v116, v176, v167);
													v359 = bsl_r(v350, cne_r(v357, splat(4294967295u32 as u32)), v348);
													v362 = v359;
													break 'b50;
												} else {
													v362 = v348;
													break 'b50;
												}
											}
											v364 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v202.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v365 = and_r(v340, v364);
											v366 = bic_r(v340, v364);
											v367 = ceq_r(v347, splat(0u32 as u32));
											v369 = bsl_r(v365, and_r(v367, v362), v334);
											v370 = any(&v366);
											if v370 {
												v372 = v367;
												v373 = and_r(v366, v372);
												v374 = bic_r(v366, v372);
												v376 = bsl_r(v373, ceq_r(v362, R([vdupq_n_u32(0); 1])), v369);
												v377 = any(&v374);
												if v377 {
													'b62: {
														v381 = ceq_r(and_r(v347, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v382 = v381;
														v383 = and_r(v374, v382);
														v384 = any(&v383);
														if v384 {
															v387 = (fp as u64).wrapping_add(33280);
															core::ptr::copy((v76 as u64) as *const u8, (v387 as u64) as *mut u8, 176);
															v389 = (fp as u64).wrapping_add(38912);
															core::ptr::copy((v180 as u64) as *const u8, (v389 as u64) as *mut u8, 48);
															v391 = (((v389 as u64)) as *const u64).read_unaligned();
															v392 = (fp as u64).wrapping_add(38936);
															v393 = (((v392 as u64)) as *const u32).read_unaligned();
															v394 = add_r(splat(v393 as u32), v295);
															v398 = ldg_u32_o((0u64.wrapping_add((v391 as u64))) as *const u8, ix_on(v383, v394), 4);
															v399 = i02b4556c8eeca10f(cx, fp.wrapping_add(41472), v383, v387, v398);
															v401 = sub_r(and_r(v347, splat(268435455u32 as u32)), splat(1u32 as u32));
															v403 = lda_u64_o(add64(v399, splat64(600u64 as u64)), v383);
															v409 = lda_u32_o(add64(v399, add64(v403, cat_w(mul_r(splat(4u32 as u32), v401), R([vdupq_n_u32(0); 1])))), v383);
															v411 = bsl_r(v383, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v409.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v381);
															v414 = v411;
															break 'b62;
														} else {
															v414 = v381;
															break 'b62;
														}
													}
													v415 = bsl_r(v374, v414, v376);
													v354 = v415;
													break 'b49;
												} else {
													v354 = v376;
													break 'b49;
												}
											} else {
												v354 = v369;
												break 'b49;
											}
										} else {
											v354 = v334;
											break 'b49;
										}
									}
									v355 = any(&v341);
									if v355 {
										'b59: {
											v417 = ceq_r(v167, splat(4294967295u32 as u32));
											v418 = v417;
											v419 = bic_r(v341, v418);
											v420 = any(&v419);
											if v420 {
												v423 = i21d95e48fb404d00(cx, fp.wrapping_add(33280), v419, v76, v130, v133, v136, v139, v180, v142, v116, v176, v167);
												v424 = cne_r(v423, splat(4294967295u32 as u32));
												v425 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v202.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v426 = and_r(v424, splat(1));
												v429 = bsl_r(v419, ceq_r(v426, and_r(v425, splat(1))), v417);
												v432 = v429;
												break 'b59;
											} else {
												v432 = v417;
												break 'b59;
											}
										}
										v433 = bsl_r(v341, v432, v354);
										v312 = v433;
										break 'b33;
									} else {
										v312 = v354;
										break 'b33;
									}
								} else {
									v312 = v334;
									break 'b33;
								}
							} else {
								v312 = v292;
								break 'b33;
							}
						}
						v314 = ceq_r(v312, R([vdupq_n_u32(0); 1]));
						v315 = and_r(v160, v314);
						v316 = any(&v315);
						if v316 {
							v435 = (((v146 as u64)) as *const u32).read_unaligned();
							v439 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v435 as u32), v116), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v439, 1, v315, splat(1879048191u32 as u32));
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

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d1eba97c3117952(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = id8df326d953993b2(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d7b06cb0eb02ecd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v203: u32;
	let mut v184: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u32;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v200: bool;
	let mut v171: u32;
	let mut v182: u32;
	let mut v173: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v229: u32;
	let mut v298: u32;
	let mut v250: u32;
	let mut v251: u32;
	let mut v274: u32;
	let mut v238: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v266: u32;
	let mut v304: u32;
	let mut v258: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(25600), v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i9fe067fbecc18c0b(cx, fp.wrapping_add(25600), v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i3e2f36f8174a147d(cx, fp.wrapping_add(25600), v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					'b16: {
						v124 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v125 = i66e97e4abdc83e73(cx, fp.wrapping_add(25600), v119, v63, v124);
						v126 = ic557a4edd1777be7(cx, fp.wrapping_add(25600), v119, v63, v80);
						if v120 {
							if ((0u32 < v126)) {
								(v129, v130, v131, v132, v133) = (0u32, 0u32, 0u32, 0u32, 0u32);
								'l17: loop {
									'b27: {
										v135 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
										v139 = (((v125.wrapping_add(((v135.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v143 = (((v125.wrapping_add(((v135.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v144 = v130.wrapping_add(v139);
										v147 = (((v125.wrapping_add(((v135 as u64))) as u64)) as *const u32).read_unaligned();
										v149 = v131.wrapping_add(v139.wrapping_mul(v147));
										if ((v139 > 0u32)) {
											v162 = (v143 & 65535u32);
											if ((v162 > v132)) {
												v168 = v162;
												break 'b27;
											} else {
												v168 = v132;
												break 'b27;
											}
										} else {
											v168 = v132;
											break 'b27;
										}
									}
									v171 = v133.wrapping_add(v139.wrapping_mul(v143.wrapping_shr(16u32 as u32)));
									if v120 {
										v173 = v129.wrapping_add(1u32);
										if v120 {
											if ((v173 < v126)) {
												(v129, v130, v131, v132, v133) = (v173, v144, v149, v168, v171);
												continue 'l17;
											} else {
												(v152, v153, v154, v155) = (v171, v144, v149, v168);
												break 'b16;
											}
										} else {
											(v152, v153, v154, v155) = (v171, v144, v149, v168);
											break 'b16;
										}
									} else {
										(v152, v153, v154, v155) = (v171, v144, v149, v168);
										break 'b16;
									}
								}
							} else {
								(v152, v153, v154, v155) = (0u32, 0u32, 0u32, 0u32);
								break 'b16;
							}
						} else {
							(v152, v153, v154, v155) = (0u32, 0u32, 0u32, 0u32);
							break 'b16;
						}
					}
					'b24: {
						if v120 {
							v203 = 2u32.wrapping_mul(v152);
							if ((16u32 < v203)) {
								v181 = 16u32;
								'l28: loop {
									v182 = v181.wrapping_mul(2u32);
									if v120 {
										if ((v182 < v203)) {
											v181 = v182;
											continue 'l28;
										} else {
											v184 = v182;
											break 'b24;
										}
									} else {
										v184 = v182;
										break 'b24;
									}
								}
							} else {
								v184 = 16u32;
								break 'b24;
							}
						} else {
							v184 = 16u32;
							break 'b24;
						}
					}
					v187 = 1200u32.wrapping_add(16u32.wrapping_mul(v126)).wrapping_add(7u32);
					v188 = (!7u32);
					v189 = (v187 & v188);
					v191 = v189.wrapping_add(8u32.wrapping_mul(v184));
					v192 = 4u32.wrapping_mul(v153);
					v193 = v191.wrapping_add(v192);
					v196 = (v193.wrapping_add(v192).wrapping_add(7u32) & v188);
					v198 = v196.wrapping_add(4u32.wrapping_mul(v154));
					v200 = idcafb06b740162c5(cx, fp.wrapping_add(25600), v119, v88, 10u32, ((v198 as u64)));
					if ((!v200)) {
						return ;
					} else {
						if v120 {
							'b47: {
								if v120 {
									if ((0u32 < v126)) {
										(v218, v219, v220) = (0u32, 0u32, v196);
										'l48: loop {
											'b58: {
												v222 = 1200u32.wrapping_add(16u32.wrapping_mul(v218));
												v224 = v125.wrapping_add(((v222 as u64)));
												v225 = (((v224 as u64)) as *const u32).read_unaligned();
												v229 = (((v125.wrapping_add(((v222.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v224 as u64)) as *mut u32).write_unaligned(v219);
												if v120 {
													if ((0u32 < v229)) {
														(v238, v239, v240) = (v219, v220, 0u32);
														'l60: loop {
															(((v125.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *mut u32).write_unaligned(v239);
															v246 = v238.wrapping_add(1u32);
															v248 = v239.wrapping_add(4u32.wrapping_mul(v225));
															if v120 {
																v258 = v240.wrapping_add(1u32);
																if v120 {
																	if ((v258 < v229)) {
																		(v238, v239, v240) = (v246, v248, v258);
																		continue 'l60;
																	} else {
																		(v250, v251) = (v246, v248);
																		break 'b58;
																	}
																} else {
																	(v250, v251) = (v246, v248);
																	break 'b58;
																}
															} else {
																(v250, v251) = (v246, v248);
																break 'b58;
															}
														}
													} else {
														(v250, v251) = (v219, v220);
														break 'b58;
													}
												} else {
													(v250, v251) = (v219, v220);
													break 'b58;
												}
											}
											if v120 {
												v266 = v218.wrapping_add(1u32);
												if v120 {
													if ((v266 < v126)) {
														(v218, v219, v220) = (v266, v250, v251);
														continue 'l48;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
									} else {
										break 'b47;
									}
								} else {
									break 'b47;
								}
							}
							'b55: {
								if v120 {
									v298 = 2u32.wrapping_mul(v184);
									if ((0u32 < v298)) {
										v274 = 0u32;
										'l59: loop {
											(((v125.wrapping_add(((v189.wrapping_add(4u32.wrapping_mul(v274)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											if v120 {
												v304 = v274.wrapping_add(1u32);
												if v120 {
													if ((v304 < v298)) {
														v274 = v304;
														continue 'l59;
													} else {
														break 'b55;
													}
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										}
									} else {
										break 'b55;
									}
								} else {
									break 'b55;
								}
							}
							(((v125.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v126);
							(((v125.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(v153);
							(((v125.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(v155);
							(((v125.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(v184);
							(((v125.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v189);
							(((v125.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(v191);
							(((v125.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(v193);
							(((v125.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(v198);
							return ;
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
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d7c06a67c5e6dee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	'b4: {
		v3 = k;
		v18 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = bsl_r(v3, { let w0 = words1(a3); let w1 = words1(splat(v18 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v22 = ieed2ee371f0d7406(cx, fp.wrapping_add(24576), v3, v20, v21);
		v25 = v18.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v25)) {
			v28 = 1u32;
			'l3: loop {
				v29 = v28.wrapping_mul(2u32);
				v30 = any(&v3);
				if v30 {
					if ((v29 < v25)) {
						v28 = v29;
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = a2.wrapping_add(232u64);
		v35 = ib3382f1438a73b13(cx, fp.wrapping_add(24576), v3, v33, v20, v22, bsl_r(v3, { let w0 = words1(a3); let w1 = words1(splat(v18 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
		v36 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(24576), v3, 0u64, splat(0u32 as u32), v35);
		v37 = mul_r(v21, splat(v32 as u32));
		v39 = lo::<1, 2>(shr64(v35, (32u64 as u32) % 64));
		v43 = i1fe5352d1fe00866(cx, fp.wrapping_add(24576), v3, a1, v20, v32, add_r(v37, and_r(v39, splat(v32.wrapping_sub(1u32) as u32))));
		v44 = lo::<1, 2>(v36);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = and_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			{ let a = at(0u64.wrapping_add((a1 as u64)), v43, 1); let xs = words1(v44); let ys = [0; 8]; let b = bits(&v47); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b11;
		} else {
			break 'b11;
		}
	}
	v63 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
	v65 = cne_r(v63, splat(0u32 as u32));
	v66 = and_r(v3, v65);
	v67 = any(&v66);
	if v67 {
		{ let a = at(0u64.wrapping_add((a1 as u64)).wrapping_add(4u64), v43, 1); let xs = words1(v63); let ys = [0; 8]; let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs1(o) };
		return ;
	} else {
		return ;
	}
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d7fc9b5ece23759(cx: Cx) {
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
	i92f550f243030f44(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d94517d19920c9e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = id8df326d953993b2(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i6b3b71a524b0b361(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						i6434407df4d9895d(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		ie48661a1f485612c(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d94bf75afe11301(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v73: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u64;
	let mut v169: i64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v276: i64;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v458: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v315: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v375: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v349: i64;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v388: i64;
	let mut v389: R<2>;
	let mut v390: i64;
	let mut v392: i64;
	let mut v393: R<2>;
	let mut v397: R<1>;
	let mut v398: u32;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v406: R<1>;
	let mut v410: R<1>;
	let mut v408: R<1>;
	let mut v411: u32;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v428: i64;
	let mut v429: i64;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v445: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i940ea147be852818(cx, fp.wrapping_add(6144), v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = ie787afc1c5cdad3c(cx, fp.wrapping_add(6144), v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = iefda9ab20e1a325b(cx, fp.wrapping_add(6144), v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i9b68099f6d0d4a3a(cx, fp.wrapping_add(5120), v106, a0, a2, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v110, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v114 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v115 = orr_r(v54, v80);
						(v118, v119) = (v115, v114);
						break 'b17;
					} else {
						(v118, v119) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v120 = bic_r(v77, v118);
				v121 = any(&v120);
				if v121 {
					'b22: {
						v123 = i478f9f0824a9f3d6(cx, fp.wrapping_add(5120), v120, a0, v76, 29u32);
						v125 = cne_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(v76)[last(&v126)] as u32));
							v131 = bsl_r(v126, splat(6u32 as u32), v119);
							v132 = orr_r(v118, v126);
							(v135, v136) = (v132, v131);
							break 'b22;
						} else {
							(v135, v136) = (v118, v119);
							break 'b22;
						}
					}
					v137 = bic_r(v120, v135);
					v138 = any(&v137);
					if v138 {
						'b27: {
							v140 = ia91c9446026075fa(cx, fp.wrapping_add(5120), v137, a0, a2, 28u32);
							v142 = cne_r(v140, splat(4294967295u32 as u32));
							v143 = and_r(v137, v142);
							v144 = any(&v143);
							if v144 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v148 = bsl_r(v143, splat(7u32 as u32), v136);
								v149 = orr_r(v135, v143);
								(v152, v153) = (v149, v148);
								break 'b27;
							} else {
								(v152, v153) = (v135, v136);
								break 'b27;
							}
						}
						v154 = bic_r(v137, v152);
						v155 = any(&v154);
						if v155 {
							v157 = (fp as u64).wrapping_add(1792);
							v158 = ie9186eb6e3b4878f(cx, fp.wrapping_add(5120), v154, a0, v76, v157, a3);
							v160 = cne_r(v158, splat(4294967295u32 as u32));
							v161 = and_r(v154, v160);
							v162 = bsl_r(v161, v158, v153);
							v163 = orr_r(v152, v161);
							v164 = bic_r(v154, v163);
							v165 = any(&v164);
							if v165 {
								'b34: {
									v168 = a0.wrapping_add(168u64);
									v169 = (((v168 as u64)) as *const i64).read_unaligned();
									v170 = (a2 as i64);
									v171 = (((v157 as u64)) as *const i64).read_unaligned();
									i1d58ce66bdd976cb(cx, fp.wrapping_add(5120), v164, a1, 0u32, splat64(v169 as u64), splat64(v170 as u64), splat64(v171 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v173 = i478f9f0824a9f3d6(cx, fp.wrapping_add(5120), v164, a0, v76, 30u32);
									v175 = cne_r(v173, splat(4294967295u32 as u32));
									v176 = and_r(v164, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i610c0ae65b989039(cx, fp.wrapping_add(5120), v176, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v173, a3);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v176, v182);
										v184 = bsl_r(v183, v180, v162);
										v185 = orr_r(v163, v183);
										(v188, v189) = (v185, v184);
										break 'b34;
									} else {
										(v188, v189) = (v163, v162);
										break 'b34;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									v193 = ia91c9446026075fa(cx, fp.wrapping_add(5120), v190, a0, a2, 27u32);
									v195 = ceq_r(v193, splat(4294967295u32 as u32));
									v196 = and_r(v190, v195);
									v197 = bsl_r(v196, splat(4294967295u32 as u32), v189);
									v198 = orr_r(v188, v196);
									v199 = bic_r(v190, v198);
									v200 = any(&v199);
									if v200 {
										'b41: {
											v203 = iefda9ab20e1a325b(cx, fp.wrapping_add(6144), v199, a0, v193);
											v206 = cne_r(and_r(v203, splat(65535u32 as u32)), splat(23u32 as u32));
											v207 = and_r(v199, v206);
											v208 = any(&v207);
											if v208 {
												(((a3 as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v207)] as u32));
												v212 = bsl_r(v207, splat(8u32 as u32), v197);
												v213 = orr_r(v198, v207);
												(v216, v217) = (v213, v212);
												break 'b41;
											} else {
												(v216, v217) = (v198, v197);
												break 'b41;
											}
										}
										v218 = bic_r(v199, v216);
										v219 = any(&v218);
										if v219 {
											v221 = (((v58 as u64)) as *const u64).read_unaligned();
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = ie787afc1c5cdad3c(cx, fp.wrapping_add(6144), v218, v221, v60, v222, v193);
											(v226, v227, v228, v229, v230, v231, v232, v233) = (v218, v223, v216, splat(v8 as u32), splat((0i64 as i32) as u32), v217, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v234 = any(&v226);
													if v234 {
														v242 = cne_r(v227, splat(4294967295u32 as u32));
														v243 = and_r(v226, v242);
														v244 = any(&v243);
														if v244 {
															'b54: {
																v247 = i17e2cca16d2c06f0(cx, fp.wrapping_add(5120), v243, a0, v227);
																v249 = ceq_r(v247, R([vdupq_n_u32(0); 1]));
																v250 = and_r(v243, v249);
																v251 = bic_r(v243, v250);
																v252 = bic_r(v251, v228);
																v253 = any(&v252);
																if v253 {
																	'b55: {
																		v256 = iefda9ab20e1a325b(cx, fp.wrapping_add(6144), v252, a0, v227);
																		v258 = bsl_r(v252, and_r(v256, splat(65535u32 as u32)), v229);
																		v260 = ceq_r(v258, splat(25u32 as u32));
																		v261 = and_r(v252, v260);
																		v262 = bic_r(v252, v260);
																		v263 = any(&v261);
																		if v263 {
																			v276 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v277 = i2f65b623578d7bc6(cx, fp.wrapping_add(5120), v261, a0, a1, splat(a2 as u32), v230, splat64(v276 as u64), v227, a3);
																			v279 = cne_r(v277, splat(4294967295u32 as u32));
																			v280 = and_r(v261, v279);
																			v281 = bsl_r(v280, v277, v231);
																			v282 = orr_r(v228, v280);
																			(v285, v286) = (v281, v282);
																			break 'b55;
																		} else {
																			(v285, v286) = (v231, v228);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v287 = any(&v262);
																		if v287 {
																			'b65: {
																				v290 = ceq_r(v258, splat(26u32 as u32));
																				v291 = and_r(v262, v290);
																				v292 = bic_r(v262, v290);
																				v293 = any(&v291);
																				if v293 {
																					'b66: {
																						v305 = i478f9f0824a9f3d6(cx, fp.wrapping_add(5120), v291, a0, v227, 33u32);
																						v307 = ceq_r(v305, splat(4294967295u32 as u32));
																						v308 = and_r(v291, v307);
																						v309 = any(&v308);
																						if v309 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v308)] as u32));
																							v318 = bsl_r(v308, splat(9u32 as u32), v285);
																							v319 = orr_r(v286, v308);
																							(v322, v323) = (v319, v318);
																							break 'b66;
																						} else {
																							(v322, v323) = (v286, v285);
																							break 'b66;
																						}
																					}
																					v324 = bic_r(v291, v250);
																					v325 = bic_r(v324, v322);
																					v326 = any(&v325);
																					if v326 {
																						'b78: {
																							v328 = iefda9ab20e1a325b(cx, fp.wrapping_add(6144), v325, a0, v305);
																							v330 = bsl_r(v325, and_r(v328, splat(65535u32 as u32)), v232);
																							v332 = cne_r(v330, splat(25u32 as u32));
																							v333 = and_r(v325, v332);
																							v334 = any(&v333);
																							if v334 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v305)[last(&v333)] as u32));
																								v338 = bsl_r(v333, splat(10u32 as u32), v323);
																								v339 = orr_r(v322, v333);
																								(v342, v343) = (v339, v338);
																								break 'b78;
																							} else {
																								(v342, v343) = (v322, v323);
																								break 'b78;
																							}
																						}
																						v344 = bic_r(v325, v250);
																						v345 = bic_r(v344, v342);
																						v346 = any(&v345);
																						if v346 {
																							v349 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v350 = i2f65b623578d7bc6(cx, fp.wrapping_add(5120), v345, a0, a1, splat(a2 as u32), v230, splat64(v349 as u64), v305, a3);
																							v352 = cne_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v345, v352);
																							v354 = bsl_r(v353, v350, v343);
																							v355 = orr_r(v342, v353);
																							(v312, v313, v314) = (v354, v355, v330);
																							break 'b65;
																						} else {
																							(v312, v313, v314) = (v343, v342, v330);
																							break 'b65;
																						}
																					} else {
																						(v312, v313, v314) = (v323, v322, v232);
																						break 'b65;
																					}
																				} else {
																					(v312, v313, v314) = (v285, v286, v232);
																					break 'b65;
																				}
																			}
																			v315 = any(&v292);
																			if v315 {
																				'b77: {
																					v359 = ceq_r(v258, splat(27u32 as u32));
																					v360 = and_r(v292, v359);
																					v361 = bic_r(v292, v359);
																					v362 = any(&v360);
																					if v362 {
																						'b79: {
																							v365 = i478f9f0824a9f3d6(cx, fp.wrapping_add(5120), v360, a0, v227, 35u32);
																							v367 = ceq_r(v365, splat(4294967295u32 as u32));
																							v368 = and_r(v360, v367);
																							v369 = any(&v368);
																							if v369 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v368)] as u32));
																								v378 = bsl_r(v368, splat(11u32 as u32), v312);
																								v379 = orr_r(v313, v368);
																								(v382, v383) = (v379, v378);
																								break 'b79;
																							} else {
																								(v382, v383) = (v313, v312);
																								break 'b79;
																							}
																						}
																						v384 = bic_r(v360, v250);
																						v385 = bic_r(v384, v382);
																						v386 = any(&v385);
																						if v386 {
																							v388 = (((v168 as u64)) as *const i64).read_unaligned();
																							v389 = sx64(v230);
																							v390 = ((-1i64 as i32) as i64);
																							v392 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v393 = iaa64c152b94178e4(cx, fp.wrapping_add(5120), v385, a0, v365);
																							i1d58ce66bdd976cb(cx, fp.wrapping_add(5120), v385, a1, 1u32, splat64(v388 as u64), splat64(v170 as u64), v389, v390, splat64(v392 as u64), v393);
																							if v386 {
																								(v397, v398, v399, v400, v401) = (v385, 0u32, v233, v383, v382);
																								'l88: loop {
																									'b91: {
																										if ((v398 == 0u32)) {
																											v406 = bsl_r(v397, splat(34u32 as u32), v399);
																											v410 = v406;
																											break 'b91;
																										} else {
																											v408 = bsl_r(v397, splat(36u32 as u32), v399);
																											v410 = v408;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v411 = (words1(v410)[first(&v397) & 7] as u32);
																										v412 = i478f9f0824a9f3d6(cx, fp.wrapping_add(5120), v397, a0, v227, v411);
																										v414 = ceq_r(v412, splat(4294967295u32 as u32));
																										v415 = and_r(v397, v414);
																										v416 = any(&v415);
																										if v416 {
																											(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v415)] as u32));
																											v419 = bsl_r(v415, splat(12u32 as u32), v400);
																											v420 = orr_r(v401, v415);
																											(v423, v424) = (v420, v419);
																											break 'b94;
																										} else {
																											(v423, v424) = (v401, v400);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v425 = bic_r(v397, v423);
																										v426 = any(&v425);
																										if v426 {
																											v428 = (((v168 as u64)) as *const i64).read_unaligned();
																											v429 = (v398 as i64);
																											i1d58ce66bdd976cb(cx, fp.wrapping_add(5120), v425, a1, 2u32, splat64(v428 as u64), splat64(v170 as u64), v389, v390, splat64(v429 as u64), cat_w(v412, R([vdupq_n_u32(0); 1])));
																											v432 = i41a227ea61f739c5(cx, fp.wrapping_add(5120), v425, a0, a1, v412, a3);
																											v434 = cne_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v425, v434);
																											v436 = bsl_r(v435, v432, v424);
																											v437 = orr_r(v423, v435);
																											(v440, v441) = (v437, v436);
																											break 'b97;
																										} else {
																											(v440, v441) = (v423, v424);
																											break 'b97;
																										}
																									}
																									v442 = bic_r(v397, v440);
																									v443 = any(&v442);
																									if v443 {
																										v445 = v398.wrapping_add(1u32);
																										if v443 {
																											if ((v445 < 2u32)) {
																												(v397, v398, v399, v400, v401) = (v442, v445, v410, v441, v440);
																												continue 'l88;
																											} else {
																												(v372, v373, v374) = (v441, v440, v410);
																												break 'b77;
																											}
																										} else {
																											(v372, v373, v374) = (v441, v440, v410);
																											break 'b77;
																										}
																									} else {
																										(v372, v373, v374) = (v441, v440, v410);
																										break 'b77;
																									}
																								}
																							} else {
																								(v372, v373, v374) = (v383, v382, v233);
																								break 'b77;
																							}
																						} else {
																							(v372, v373, v374) = (v383, v382, v233);
																							break 'b77;
																						}
																					} else {
																						(v372, v373, v374) = (v312, v313, v233);
																						break 'b77;
																					}
																				}
																				v375 = any(&v361);
																				if v375 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v361)] as u32));
																					v454 = bsl_r(v361, splat(13u32 as u32), v372);
																					v455 = orr_r(v373, v361);
																					(v296, v297, v298, v299) = (v455, v454, v314, v374);
																					break 'b62;
																				} else {
																					(v296, v297, v298, v299) = (v373, v372, v314, v374);
																					break 'b62;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v313, v312, v314, v233);
																				break 'b62;
																			}
																		} else {
																			(v296, v297, v298, v299) = (v286, v285, v232, v233);
																			break 'b62;
																		}
																	}
																	v300 = bic_r(v252, v250);
																	v301 = bic_r(v300, v296);
																	v303 = bsl_r(v301, add_r(v230, splat((1i64 as i32) as u32)), v230);
																	(v266, v267, v268, v269, v270, v271) = (v296, v258, v303, v297, v298, v299);
																	break 'b54;
																} else {
																	(v266, v267, v268, v269, v270, v271) = (v228, v229, v230, v231, v232, v233);
																	break 'b54;
																}
															}
															v272 = bic_r(v243, v266);
															v273 = any(&v272);
															if v273 {
																v458 = if3a6d14ba3618fa1(cx, fp.wrapping_add(5120), v272, a0, v193, v227);
																(v226, v227, v228, v229, v230, v231, v232, v233) = (v272, v458, v266, v267, v268, v269, v270, v271);
																continue 'l44;
															} else {
																(v236, v237) = (v266, v269);
																break 'b49;
															}
														} else {
															(v236, v237) = (v228, v231);
															break 'b49;
														}
													} else {
														(v236, v237) = (v228, v231);
														break 'b49;
													}
												}
												v238 = bic_r(v218, v236);
												v239 = bsl_r(v238, splat(4294967295u32 as u32), v237);
												v65 = v239;
												break 'b7;
											}
										} else {
											v65 = v217;
											break 'b7;
										}
									} else {
										v65 = v197;
										break 'b7;
									}
								} else {
									v65 = v189;
									break 'b7;
								}
							} else {
								v65 = v162;
								break 'b7;
							}
						} else {
							v65 = v153;
							break 'b7;
						}
					} else {
						v65 = v136;
						break 'b7;
					}
				} else {
					v65 = v119;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0daf07ee09bde0b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u64;
	let mut v135: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i8cd92ce5bd49c52a(cx, fp.wrapping_add(56320), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i9fe067fbecc18c0b(cx, fp.wrapping_add(56320), v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i3e2f36f8174a147d(cx, fp.wrapping_add(56320), v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = (fp as u64).wrapping_add(19968);
				v101 = (fp as u64).wrapping_add(26624);
				ic274448fc5f9cce2(cx, fp.wrapping_add(56320), v97, v48, v62, v65, true);
				v103 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v103 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				core::ptr::copy((v101 as u64) as *const u8, (v100 as u64) as *mut u8, 208);
				v107 = (((v101.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v108 = (fp as u64).wrapping_add(33280);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = i66e97e4abdc83e73(cx, fp.wrapping_add(56320), v97, v48, v110);
				v112 = (fp as u64).wrapping_add(35328);
				i2aad52c6f8475174(cx, fp.wrapping_add(56320), v97, v111, v107);
				v114 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 64);
				core::ptr::copy((v112 as u64) as *const u8, (v108 as u64) as *mut u8, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = i66e97e4abdc83e73(cx, fp.wrapping_add(56320), v97, v48, v117);
				v119 = (fp as u64).wrapping_add(37632);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = i66e97e4abdc83e73(cx, fp.wrapping_add(56320), v97, v48, v121);
				v123 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v108 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
				v125 = (((v123 as u64)) as *const u64).read_unaligned();
				v127 = (((v125.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v128 = (fp as u64).wrapping_add(40960);
				i1118af07ee5db4a2(cx, fp.wrapping_add(56320), v97, v122, v100, v127);
				v130 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
				core::ptr::copy((v128 as u64) as *const u8, (v119 as u64) as *mut u8, 104);
				v133 = (fp as u64).wrapping_add(44288);
				i741472129223c201(cx, fp.wrapping_add(56320), v97, v100, v108, v118, v119);
				v135 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 352);
				i79edd8722384a453(cx, fp.wrapping_add(56320), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0db02912fcf717f9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v12 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words1(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = i75292d8800a24250(cx, fp.wrapping_add(3072), v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0deee49e3a339e49(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = i995e35ef5cf1faa3(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = if32143b614476747(cx, fp.wrapping_add(2048), v1, a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0df2c2ffc7ca27c8(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ifd4da32ca0dc1fbb(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

