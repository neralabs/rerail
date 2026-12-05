//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_rhead`, called.
pub(super) unsafe fn i7ec7f67381912873(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (cx.fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wave_head_size_inner`, called.
pub(super) unsafe fn i7ed66424535a7245(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v150: u64;
	let mut v151: u32;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v166: u32;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v198: bool;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v193: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v201: R<2>;
	let mut v206: u64;
	let mut v207: bool;
	let mut v225: u32;
	let mut v226: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: R<2>;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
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
			v117 = cne_r(v85, splat(0u32 as u32));
			v118 = and_r(v104, v117);
			v119 = orr_r(v103, v118);
			v120 = bic_r(v104, v119);
			v121 = any(&v120);
			if v121 {
				v125 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v125);
				v128 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v128);
				v130 = (((v74 as u64)) as *const u32).read_unaligned();
				(v133, v134, v135, v136) = (v120, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v137 = any(&v133);
						if v137 {
							v143 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v145 = clt_r(v134, splat(v143 as u32));
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								'b22: {
									v150 = v126.wrapping_add(324u64);
									v151 = (((v150 as u64)) as *const u32).read_unaligned();
									v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), v134), splat(3u32 as u32))));
									v158 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v146, v155), 1);
									v161 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v158.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
									v162 = and_r(v146, v161);
									v163 = any(&v162);
									if v163 {
										v166 = (((v150 as u64)) as *const u32).read_unaligned();
										v170 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v166 as u32), v134), splat(0u32 as u32))));
										v173 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v162, v170), 1);
										v174 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v162, v129, v173, v130);
										v175 = add_r(v174, splat(8u32 as u32));
										v178 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v162, v175), 1);
										v180 = bsl_r(v162, add_r(v135, splat(1u32 as u32)), v135);
										v182 = cgt_r(v178, v136);
										v183 = and_r(v162, v182);
										v184 = bsl_r(v183, v178, v136);
										(v187, v188) = (v180, v184);
										break 'b22;
									} else {
										(v187, v188) = (v135, v136);
										break 'b22;
									}
								}
								v189 = bic_r(v146, v119);
								v190 = any(&v189);
								if v190 {
									v193 = bsl_r(v189, add_r(v134, splat(1u32 as u32)), v134);
									(v133, v134, v135, v136) = (v189, v193, v187, v188);
									continue 'l13;
								} else {
									(v139, v140) = (v187, v188);
									break 'b18;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b18;
							}
						} else {
							(v139, v140) = (v135, v136);
							break 'b18;
						}
					}
					(v196, v197) = (v120, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v198 = any(&v196);
							if v198 {
								v212 = clt_r(v197, mul_r(splat(2u32 as u32), v139));
								v213 = and_r(v196, v212);
								v214 = any(&v213);
								if v214 {
									v218 = bsl_r(v213, mul_r(v197, splat(2u32 as u32)), v197);
									v219 = bic_r(v213, v119);
									(v196, v197) = (v219, v218);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v201 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v197));
						v206 = (l64(cat_w(add_r(v201, mul_r(mul_r(splat(8u32 as u32), v140), v197)), R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
						v207 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v82, 4u32, v206);
						if ((!v207)) {
							return ;
						} else {
							if v121 {
								v225 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v225);
								(((v226.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v197)[last(&v120)] as u32));
								(((v226.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v140)[last(&v120)] as u32));
								(v233, v234) = (v120, splat(0u32 as u32));
								'l34: loop {
									v235 = any(&v233);
									if v235 {
										v239 = clt_r(v234, mul_r(splat(4u32 as u32), v197));
										v240 = and_r(v233, v239);
										v241 = any(&v240);
										if v241 {
											v245 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v234));
											{ let i = words2(v245); stj_u32(v240, splat(0u32 as u32), |j| ((0u64.wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v249 = bic_r(v240, v119);
											v250 = any(&v249);
											if v250 {
												v254 = bsl_r(v249, add_r(v234, splat(1u32 as u32)), v234);
												(v233, v234) = (v249, v254);
												continue 'l34;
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `scan_item`, called.
pub(super) unsafe fn i7edf055e036d5248(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v206: R<4>;
	let mut v210: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla((cx.fp as u64).wrapping_add(1304), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(1305), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1308), 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(1280), 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla((cx.fp as u64).wrapping_add(2304), 24);
			v37 = (l64(v35)[first(&v30) & 7] as u64);
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla((cx.fp as u64).wrapping_add(11264), 24);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(11264), &v30, 24);
			cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v30, 24);
			v42 = fla((cx.fp as u64).wrapping_add(7680), 32);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v50 = sub_r(a4, a3);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla((cx.fp as u64).wrapping_add(1280), 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla((cx.fp as u64).wrapping_add(9472), 24);
				zrob((cx.fp as u64).wrapping_add(9472), &v57, 24);
				{ let i = words2(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla((cx.fp as u64).wrapping_add(9480), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla((cx.fp as u64).wrapping_add(9484), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla((cx.fp as u64).wrapping_add(9488), 24);
				{ let i = words2(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla((cx.fp as u64).wrapping_add(10240), 24);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v57, 24);
				v74 = fla((cx.fp as u64).wrapping_add(2816), 24);
				cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v57, 24);
				cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla((cx.fp as u64).wrapping_add(7680), 32);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v57, 32);
				v80 = orr_r(v46, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v46;
				break 'b8;
			}
		}
		v84 = bic_r(v47, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla((cx.fp as u64).wrapping_add(1280), 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla((cx.fp as u64).wrapping_add(9472), 24);
					zrob((cx.fp as u64).wrapping_add(9472), &v89, 24);
					{ let i = words2(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla((cx.fp as u64).wrapping_add(9480), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla((cx.fp as u64).wrapping_add(9484), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(9488), 24);
					{ let i = words2(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla((cx.fp as u64).wrapping_add(10240), 24);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v89, 24);
					v107 = fla((cx.fp as u64).wrapping_add(2816), 24);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v89, 24);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words2(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words2(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla((cx.fp as u64).wrapping_add(1280), 32);
						v152 = fla((cx.fp as u64).wrapping_add(9472), 24);
						zrob((cx.fp as u64).wrapping_add(9472), &v147, 24);
						{ let i = words2(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla((cx.fp as u64).wrapping_add(9480), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla((cx.fp as u64).wrapping_add(9484), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla((cx.fp as u64).wrapping_add(9488), 24);
						{ let i = words2(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla((cx.fp as u64).wrapping_add(10240), 24);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v147, 24);
						v163 = fla((cx.fp as u64).wrapping_add(3840), 24);
						cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(10240), &v147, 24);
						cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(3840), iota(0), 24), &v147, 24);
						v166 = fla((cx.fp as u64).wrapping_add(7680), 32);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					'b23: {
						v175 = fla((cx.fp as u64).wrapping_add(3840), 56);
						v176 = fla((cx.fp as u64).wrapping_add(5632), 56);
						v177 = (l64(a0)[first(&v172) & 7] as u64);
						v179 = eq64(a0, splat64(v177 as u64));
						v180 = bic_r(v172, v179);
						v181 = any(&v180);
						if v181 {
							i5da8c18fdbdbf181(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
							v185 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						} else {
							if8a5ae53b6baef81(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, v177, v121);
							v189 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(5632), &v172, 56);
					v193 = and_r(v172, v131);
					v194 = bic_r(v172, v131);
					v195 = fla((cx.fp as u64).wrapping_add(3890), 56);
					v196 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v197 = and_r(v196, splat(1));
					v198 = fla((cx.fp as u64).wrapping_add(3888), 56);
					v199 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v194, and_r(v199, splat(1)), v197), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v206 = fla((cx.fp as u64).wrapping_add(1280), 32);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v194, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v210 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v172, 32);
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

/// `ord_a1`, called.
pub(super) unsafe fn i7f127556540232ea(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v52: R<4>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 2])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i2dc64096a539a990(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `phase_bloom_set`, called.
pub(super) unsafe fn i7f5922443b21f67e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(220u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i30fe8a18f258c3c1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(232u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i0bd3d816e72145fc(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, v32, v33, v22, bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v34); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
			v37 = idee32e6508f82a50(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, 0u64, 0u32, v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = i044b132291514ddf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46); let ys = [0; 8]; let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68); let ys = [0; 8]; let b = bits(&v71); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i7f59c8a639e9f52b(cx: Cx) {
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
	i116a5dbc04d23191(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn i8083239cce0dc7bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	'b3: {
		v2 = k;
		v16 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<2, 4>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<2, 4>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<2, 4>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i206b6e5b6b94e018(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `semi_change_header_items`'s chunk of every lane.
pub(super) unsafe fn i809f688e8304d7ba(cx: Cx) {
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
	ida8c554c93160255(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_number`, called.
pub(super) unsafe fn i814d65b080dc7590(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v32, a3, 1u32);
			v34 = lo::<2, 4>(v33);
			v39 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v41 = clt_r(v34, v39);
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				v50 = sub_r(v34, v39);
				v55 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v43);
				v57 = add_r(v39, mul_r(v50, v55));
				v58 = i10fe3e6cda46b731(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v43, a0, a1, a2, 0u32, a3);
				v60 = bsl_r(v43, add_r(v57, v58), v34);
				v48 = v60;
				break 'b5;
			} else {
				v48 = v34;
				break 'b5;
			}
		} else {
			v46 = ib656031be4f94f77(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn i8176c696d7c3fcb7(cx: Cx, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = (((a0 as u64)) as *const u32).read_unaligned();
	(v7, v8, v9) = (v0, splat(v5 as u32), v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = [(a0 as u64); 8]; let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_seeds`, called.
pub(super) unsafe fn i818a5fe43ef51384(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<2>;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	'b10: {
		'b5: {
			v10 = k;
			v22 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v63 = i724deeee184ef1e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
								v64 = v62.wrapping_sub(v63);
								v37 = v64;
								break 'b10;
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
				if v51 {
					v69 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v70 = i724deeee184ef1e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v10, a0, a2);
					v71 = v69.wrapping_sub(v70);
					v37 = v71;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v76 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v76 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v22 != 0u32)) {
						v85 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v87 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v88 = v85.wrapping_mul(v87);
						v37 = v88;
						break 'b10;
					} else {
						v91 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v93 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v94 = v91.wrapping_mul(v93);
						v37 = v94;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `kill_place`, called.
pub(super) unsafe fn i8192511a7e445bca(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v92: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i62230c9b63899235(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, a4), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `consolidate_ranges_items_n`, called.
pub(super) unsafe fn i81ad8342c8f300c8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v2);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = fla((cx.fp as u64).wrapping_add(39936), 216);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(7424), &v36, 216);
			v41 = fla((cx.fp as u64).wrapping_add(40120), 216);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(40120)) as *const u8, iota(0), 216);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v36);
			v45 = add_r(v44, splat(8u32 as u32));
			v46 = fla((cx.fp as u64).wrapping_add(25600), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			v48 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v51 = fla((cx.fp as u64).wrapping_add(32512), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v56 = add_r(v50, v55);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v36, 64);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v60 = lda_u32(add64(v58, splat64(4u64 as u64)), v36);
			v61 = mul_r(v56, v60);
			v63 = cgt_r(v45, v61);
			v64 = bic_r(v36, v63);
			v66 = bsl_r(v36, bsl_r(v64, v61, v45), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

/// `ix_place_pass`, called.
pub(super) unsafe fn i81aeffa1d494ab95(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i47f5ee6c9ddd43e8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `fx_wants`, called.
pub(super) unsafe fn i81d62687cfb27141(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe fn i820b15f87484a321(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = if5f0e365d4fbcdc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_write_items`'s chunk of every lane.
pub(super) unsafe fn i822f6d534a1e5f1d(cx: Cx) {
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
	i87bf6816d31e2c19(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_rel`, called.
pub(super) unsafe fn i82514647f182f191(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v42: bool;
	let mut v33: R<2>;
	let mut v47: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: u8;
	let mut v66: u32;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v68: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: u8;
	let mut v31: R<2>;
	let mut v52: u32;
	let mut v59: u32;
	'b5: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b8: {
				if v15 {
					'b9: {
						v42 = (a1 < 8u32);
						if v42 {
							v47 = a1;
							break 'b9;
						} else {
							v47 = 8u32;
							break 'b9;
						}
					}
					if ((0u32 < v47)) {
						(v21, v22) = (splat(if false { u32::MAX } else { 0 }), 0u32);
						'l15: loop {
							v23 = v21;
							v24 = bic_r(v14, v23);
							v28 = (((base_on(&v24, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v31 = orr_r(v21, ceq_r(splat(((v28 as u32)) as u32), a2));
							if v15 {
								v52 = v22.wrapping_add(1u32);
								if v15 {
									'b22: {
										if v42 {
											v59 = a1;
											break 'b22;
										} else {
											v59 = 8u32;
											break 'b22;
										}
									}
									if ((v52 < v59)) {
										(v21, v22) = (v31, v52);
										continue 'l15;
									} else {
										v33 = v31;
										break 'b8;
									}
								} else {
									v33 = v31;
									break 'b8;
								}
							} else {
								v33 = v31;
								break 'b8;
							}
						}
					} else {
						v33 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v33 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			}
			'b14: {
				v35 = ceq_r(v33, R([vdupq_n_u32(0); 2]));
				v36 = bic_r(v14, v35);
				v38 = (((base_on(&v36, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
				if ((((v38 as u32)) == 0u32)) {
					v66 = 1u32;
					break 'b14;
				} else {
					v66 = 0u32;
					break 'b14;
				}
			}
			v68 = bsl_r(v14, bsl_r(v36, splat(v66 as u32), splat(2u32 as u32)), splat(0u32 as u32));
			v19 = v68;
			break 'b5;
		} else {
			v19 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v19;
}

/// `wv_value`, called.
pub(super) unsafe fn i829e7c410f66dfb2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a4), v38)));
					v47 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v44), 1);
					v49 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47));
					v52 = ld_u64((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v30, v49), 1);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v73 as u32), a4), v71)));
						v80 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v67, v77), 1);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = i9b6501f6e80c2191(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `ch_step_arg`, called.
pub(super) unsafe fn i82e1d648559bb3f9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: i64, a3: i64, a4: R<2>, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: i64;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v13 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a4);
		v15 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a4);
		v16 = a5.wrapping_add(1u32);
		v17 = i14c7f109b08cfd46(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v14, v15);
		v18 = ceq_r(splat(v16 as u32), v17);
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v20, a0, v13, a4);
			v24 = fla((cx.fp as u64).wrapping_add(16128), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v20, a0, v23);
			v26 = fla((cx.fp as u64).wrapping_add(28160), 80);
			cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v20, 80);
			v28 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v20, v24, a4, splat(4u32 as u32));
			v30 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v20, eq64(v28, splat64(((v30 as i64)) as u64)), v18);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v18;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	v39 = ((-1i64 as i32) as i64);
	v42 = id5da9e6d940650bf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v14, v15, bsl_w(v38, splat64(((a5 as i64)) as u64), splat64(v39 as u64)));
	return v42;
}

/// `wv_first`, called.
pub(super) unsafe fn i82fc43593483e122(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i563dfa148b9776ac(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn i8317dec08bed4329(cx: Cx) {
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
	idd161c629f9fb8ff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_settle`'s chunk of every lane.
pub(super) unsafe fn i8358b75222f0e575(cx: Cx) {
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
	i7a82dfad8a6c613b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_walk`, called.
pub(super) unsafe fn i836439a339bc2fd9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v142: R<2>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	'b5: {
		v3 = k;
		v23 = (l64(a0)[first(&v3) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = (l64(a4)[first(&v3) & 7] as u64);
		v29 = eq64(a4, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a0, splat64(208u64 as u64));
			v35 = fla((cx.fp as u64).wrapping_add(13824), 56);
			cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), l64(v34), &v3, 56);
			v37 = fla((cx.fp as u64).wrapping_add(13876), 56);
			v38 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
			v39 = ceq_r(v38, splat(2u32 as u32));
			v40 = v39;
			v41 = and_r(v3, v40);
			v42 = fla((cx.fp as u64).wrapping_add(13868), 56);
			v43 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
			v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
			v46 = v45;
			v47 = and_r(v3, v46);
			v48 = fla((cx.fp as u64).wrapping_add(13864), 56);
			v49 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
			v52 = and_r(v45, cne_r(v49, splat(0u32 as u32)));
			v53 = and_r(v3, v52);
			v54 = bic_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				v61 = fla((cx.fp as u64).wrapping_add(10752), 4);
				{ let i = words2(iota(0)); stj_u32(v54, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v63 = i0e6e27015b4e5ad2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v54, a0, a1, a2, v61);
				v65 = ceq_r(v63, splat(4294967295u32 as u32));
				v66 = and_r(v54, v65);
				v67 = orr_r(v53, v66);
				v68 = bic_r(v54, v67);
				v69 = any(&v68);
				if v69 {
					v73 = lda_u64(add64(a0, splat64(224u64 as u64)), v68);
					v74 = fla((cx.fp as u64).wrapping_add(19456), 56);
					cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 56), l64(v34), &v68, 56);
					v76 = ld_u64(((cx.fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
					v77 = fla((cx.fp as u64).wrapping_add(19488), 56);
					v78 = ld_u32(((cx.fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
					v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v68);
					v84 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v68, a0, v83);
					v86 = lda_u32(add64(v84, splat64(344u64 as u64)), v68);
					v87 = sub_r(v86, splat(1u32 as u32));
					v88 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v68, a0);
					v91 = lda_u32(add64(v73, cat_w(v63, R([vdupq_n_u32(0); 2]))), v68);
					(v94, v95, v96, v97, v98) = (v68, v91, v67, a6, a6);
					'l8: loop {
						'b13: {
							v99 = any(&v94);
							if v99 {
								v108 = cne_r(v95, splat(0u32 as u32));
								v109 = and_r(v94, v108);
								v110 = any(&v109);
								if v110 {
									'b18: {
										v113 = sub_r(v95, splat(1u32 as u32));
										v114 = ic378ea87ccefceef(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v109, a0, a1, v84, v113);
										v115 = v114;
										v116 = and_r(v109, v115);
										v117 = any(&v116);
										if v117 {
											v121 = ne64(v88, splat64(0u64 as u64));
											v122 = and_r(v116, v121);
											v123 = any(&v122);
											if v123 {
												{ let a = l64(add64(v88, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v122); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
												break 'b18;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									}
									'b23: {
										v127 = lda_u64(add64(v84, splat64(600u64 as u64)), v109);
										v128 = mul_r(splat(4u32 as u32), v113);
										v133 = lda_u32(add64(v84, add64(v127, cat_w(v128, R([vdupq_n_u32(0); 2])))), v109);
										v135 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v133.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v136 = and_r(v109, v135);
										v137 = bic_r(v109, v136);
										v138 = bic_r(v137, v96);
										v139 = any(&v138);
										if v139 {
											'b24: {
												cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), l64(v34), &v138, 56);
												v146 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
												v147 = ceq_r(v146, splat(4u32 as u32));
												v148 = v147;
												v149 = and_r(v138, v148);
												v150 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
												v152 = and_r(v147, ceq_r(v150, splat(1u32 as u32)));
												v153 = v152;
												v154 = and_r(v138, v153);
												v155 = any(&v154);
												if v155 {
													v164 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v154, v84, v113, v87);
													v166 = lda_u32(add64(a0, splat64(256u64 as u64)), v154);
													v169 = bsl_r(v154, lt64s(cat_w(v166, R([vdupq_n_u32(0); 2])), v164), v152);
													v172 = v169;
													break 'b24;
												} else {
													v172 = v152;
													break 'b24;
												}
											}
											v173 = v172;
											v174 = and_r(v138, v173);
											v175 = orr_r(v136, v174);
											v176 = bic_r(v138, v175);
											v177 = bic_r(v176, v96);
											v178 = any(&v177);
											if v178 {
												v180 = i8d758ab8a3c853d3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v177, a0, a1, v84, v113);
												v182 = ceq_r(v180, R([vdupq_n_u32(0); 2]));
												v183 = and_r(v177, v182);
												v184 = orr_r(v175, v183);
												v185 = bic_r(v177, v184);
												v186 = bic_r(v185, v96);
												v187 = any(&v186);
												if v187 {
													v191 = i6b3b2338684d0960(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v186, a0, a1, orr_r(v113, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v97);
													v192 = bsl_r(v186, v191, v97);
													if a3 {
														v195 = bsl_r(v186, v191, v98);
														v196 = orr_r(v96, v186);
														(v158, v159, v160) = (v196, v192, v195);
														break 'b23;
													} else {
														(v158, v159, v160) = (v96, v192, v98);
														break 'b23;
													}
												} else {
													(v158, v159, v160) = (v96, v97, v98);
													break 'b23;
												}
											} else {
												(v158, v159, v160) = (v96, v97, v98);
												break 'b23;
											}
										} else {
											(v158, v159, v160) = (v96, v97, v98);
											break 'b23;
										}
									}
									v161 = bic_r(v109, v158);
									v162 = any(&v161);
									if v162 {
										v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(4 * r))));
										v203 = lda_u32(add64(v73, cat_w(add_r(v199, v128), R([vdupq_n_u32(0); 2]))), v161);
										v204 = bsl_r(v161, v203, v95);
										(v94, v95, v96, v97, v98) = (v161, v204, v158, v159, v160);
										continue 'l8;
									} else {
										(v101, v102, v103) = (v158, v159, v160);
										break 'b13;
									}
								} else {
									(v101, v102, v103) = (v96, v97, v98);
									break 'b13;
								}
							} else {
								(v101, v102, v103) = (v96, v97, v98);
								break 'b13;
							}
						}
						v104 = bic_r(v68, v101);
						v105 = bsl_r(v104, v102, v103);
						v59 = v105;
						break 'b5;
					}
				} else {
					v59 = a6;
					break 'b5;
				}
			} else {
				v59 = a6;
				break 'b5;
			}
		} else {
			v57 = i0a5bd42c825bad00(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v23, a1, a2, a3, v27, a5, a6);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `consolidate_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i83676f6afe526379(cx: Cx) {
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
	i21f9dda484d0665b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_size`, called.
pub(super) unsafe fn i83b9558d7ca465dd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<2, 4>(shr64(v24, (32u64 as u32) % 64));
			v28 = i74c410f0fa8ff9eb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<2, 4>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i7602b34f02338295(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `k0_start`, called.
pub(super) unsafe fn i83e1d769c9ed9209(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 420u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

