//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `delta_guard_inner`, called.
pub(super) unsafe fn ib31a65f9b3fce6d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<2>) {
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
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: u64;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v108: R<2>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v147: R<2>;
	let mut v152: u32;
	let mut v160: u32;
	let mut v174: u32;
	let mut v182: u32;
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
		v77 = fla(cx.fp as u64 + 7680, 176);
		v78 = fla(cx.fp as u64 + 13312, 176);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
		v80 = (cx.fp as u64 + 38400);
		cpy(at((cx.fp as u64 + 13312), iota(0), 176), [(v80 as u64); 8], &v74, 176);
		cpy(at((cx.fp as u64 + 7680), iota(0), 176), at((cx.fp as u64 + 13312), iota(0), 176), &v74, 176);
		v83 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, v77, splat(v48 as u32));
		v84 = fla(cx.fp as u64 + 19200, 32);
		zro(at((cx.fp as u64 + 19200), iota(0), 32), &v74, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v50 as u32), |j| (((cx.fp as u64 + 19200)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v87 = fla(cx.fp as u64 + 19204, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v52 as u32), |j| (((cx.fp as u64 + 19204)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v89 = fla(cx.fp as u64 + 19208, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v54 as u32), |j| (((cx.fp as u64 + 19208)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v91 = fla(cx.fp as u64 + 19212, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v56 as u32), |j| (((cx.fp as u64 + 19212)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v93 = fla(cx.fp as u64 + 19216, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v58 as u32), |j| (((cx.fp as u64 + 19216)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 19220, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v60 as u32), |j| (((cx.fp as u64 + 19220)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v97 = fla(cx.fp as u64 + 19224, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v62 as u32), |j| (((cx.fp as u64 + 19224)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 19228, 32);
		{ let i = words2(iota(0)); stj_u32(v74, splat(v64 as u32), |j| (((cx.fp as u64 + 19228)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		(v103, v104, v105) = (v74, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					v115 = clt_r(v104, splat(v66 as u32));
					v118 = and_r(v115, clt_r(v104, splat(8u32 as u32)));
					v119 = and_r(v103, v118);
					v120 = any(&v119);
					if v120 {
						v123 = add64(v83, splat64(320u64 as u64));
						v127 = lda_u32(add64(v84, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v119);
						v131 = lda_u32(add64(v123, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 2]))), v119);
						v133 = and_r(cne_r(v131, splat(0u32 as u32)), splat(1));
						v139 = ceq_r(v133, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(splat(v68 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v104.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
						v140 = and_r(v119, v139);
						v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v105);
						v142 = bic_r(v119, v73);
						v143 = any(&v142);
						if v143 {
							v147 = bsl_r(v142, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104, v105) = (v142, v147, v141);
							continue 'l3;
						} else {
							v108 = v141;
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
						v152 = 0u32;
						'l17: loop {
							'b21: {
								if v113 {
									v160 = 0u32;
									'l20: loop {
										(((a2.wrapping_add((((v152.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v160) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v174 = v160.wrapping_add(1u32);
											if v113 {
												if ((v174 < 32u32)) {
													v160 = v174;
													continue 'l20;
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
								} else {
									break 'b21;
								}
							}
							if v113 {
								v182 = v152.wrapping_add(1u32);
								if v113 {
									if ((v182 < v70)) {
										v152 = v182;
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

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe fn ib353e0496bf2e38c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = iaa6536a2c00f47f9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `fx_hi`, called.
pub(super) unsafe fn ib3802049aec2c3c3(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn ib3ae73932b7a13b8(cx: Cx) {
	let mut v15: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v111: u32;
	let mut v115: u64;
	let mut v118: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v132: u64;
	let mut v137: u32;
	let mut v138: bool;
	let mut v152: R<2>;
	let mut v149: u32;
	let mut v150: bool;
	let mut v143: u32;
	let mut v144: bool;
	let mut v153: bool;
	let mut v161: R<2>;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v191: u32;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u32;
	let mut v169: u32;
	let mut v163: i32;
	let mut v165: R<2>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v315: R<4>;
	let mut v318: R<4>;
	let mut v321: R<4>;
	let mut v323: R<4>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v334: u64;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v341: i64;
	let mut v345: R<2>;
	let mut v304: bool;
	let mut v234: u32;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v236: u32;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v293: u32;
	let mut v252: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v352: R<4>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v360: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v294: u32;
	let mut v258: bool;
	let mut v365: R<2>;
	let mut v392: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v260: R<2>;
	let mut v368: u32;
	let mut v398: bool;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v401: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v288: R<2>;
	let mut v404: R<2>;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v773: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v752: u32;
	let mut v765: R<4>;
	let mut v768: R<4>;
	let mut v769: R<2>;
	let mut v771: bool;
	let mut v774: R<2>;
	let mut v775: u64;
	let mut v837: bool;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: u32;
	let mut v781: R<2>;
	let mut v795: R<2>;
	let mut v783: u32;
	let mut v788: u32;
	let mut v789: u64;
	let mut v790: R<2>;
	let mut v791: u32;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v471: R<4>;
	let mut v796: u32;
	let mut v804: u64;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v812: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v541: R<4>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v823: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v507: u32;
	let mut v509: R<4>;
	let mut v544: R<2>;
	let mut v545: u32;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v826: u32;
	let mut v854: u32;
	let mut v855: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v861: R<4>;
	let mut v862: u32;
	let mut v865: u64;
	let mut v866: u32;
	let mut v872: R<2>;
	let mut v873: bool;
	let mut v514: u32;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v721: R<4>;
	let mut v722: R<4>;
	let mut v724: u64;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v732: R<2>;
	let mut v877: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v879: u32;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v905: R<2>;
	let mut v575: u32;
	let mut v585: R<4>;
	let mut v586: R<2>;
	let mut v733: R<4>;
	let mut v735: u64;
	let mut v736: R<4>;
	let mut v737: R<4>;
	let mut v738: R<2>;
	let mut v739: u32;
	let mut v740: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v744: u32;
	let mut v895: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v898: u32;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v640: R<2>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v650: R<4>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v693: u32;
	let mut v668: R<4>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v677: R<4>;
	let mut v681: u32;
	let mut v657: u32;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v684: u32;
	let mut v685: u32;
	let mut v688: u64;
	let mut v689: u32;
	let mut v691: u32;
	let mut v704: u32;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 2]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = R([vdupq_n_u32(0); 2]);
		v50 = (cx.tg as u64 + 0);
		v51 = (cx.tg as u64 + 528);
		v52 = 0u32;
		v64 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
	v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v99 = iota(cx.lid0);
	v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v101 = (cx.fp as u64 + 16896);
	v102 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v104 = (cx.fp as u64 + 61952);
	{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v102 as u64) as *mut u8, 176); }
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v101 as u64) as *mut u8, 176); }
	v107 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v21, v19, v98);
	if ((v107 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v111 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v21, v19, v107);
			v115 = v17.wrapping_add((((v107.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v118 = v18.wrapping_add(((v107.wrapping_mul(v66) as u64)));
			v124 = ((v107.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v125 = v20.wrapping_add(v124);
			v126 = v21.wrapping_add(v124);
			v127 = v98.wrapping_sub(v111);
			v129 = ceq_r(v99, splat(0u32 as u32));
			v130 = any(&v129);
			if v130 {
				'b17: {
					v132 = v50.wrapping_add(0u64);
					v137 = (((v125.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v138 = (v127 >= v137);
					if v138 {
						v152 = splat(if v138 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v149 = (((v126.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v150 = (v149 != 0u32);
							if v150 {
								v161 = splat(if v150 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v157 = (((v126.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v159 = bsl_r(v129, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), splat(if v150 { u32::MAX } else { 0 }));
								v161 = v159;
								break 'b24;
							}
						}
						v163 = (words2(and_r(v161, splat(1)))[first(&v129)] as i32);
						v165 = bsl_r(v129, splat(if ((v163 != 0)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
						v152 = v165;
						break 'b17;
					}
				}
				'b26: {
					v153 = (words2(v152)[first(&v129)] != 0);
					if v153 {
						v169 = 1u32;
						break 'b26;
					} else {
						v169 = 0u32;
						break 'b26;
					}
				}
				(((v132 as u64)) as *mut u32).write_unaligned(v169);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v143 = (((v50.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v144 = (v143 != 0u32);
		if v144 {
			return;
		} else {
			v174 = (((v115.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v101, v174);
			v176 = (cx.fp as u64 + 45056);
			{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 176); }
			v178 = (((v118 as u64)) as *const u64).read_unaligned();
			v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(51712), ..cx }, v15, v176, ((v178 as u32)));
			v182 = (((v115.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v101, v182);
			v185 = (((v180.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v186 = (v185 as u32);
			v191 = (((v175.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v186)) as u64))) as u64)) as *const u32).read_unaligned();
			(v193, v194, v195, v196, v197) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), 4294967295u32);
			'l25: loop {
				v199 = ((v193 < v191));
				if v199 {
					'b33: {
						v201 = add_r(splat(v193 as u32), v99);
						v202 = clt_r(v201, splat(v191 as u32));
						v203 = v202;
						v204 = any(&v203);
						if v204 {
							v211 = bsl_r(v203, splat(420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v194);
							v215 = add_r(v211, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v201), splat(0u32 as u32))));
							v218 = ld_u32((0u64.wrapping_add((v175 as u64))) as *const u8, ix_on(v203, v215), 1);
							v220 = bsl_r(v203, ceq_r(v218, splat(4294967295u32 as u32)), v202);
							(v223, v224) = (v220, v211);
							break 'b33;
						} else {
							(v223, v224) = (v202, v194);
							break 'b33;
						}
					}
					'b41: {
						v225 = v223;
						v226 = bic_r(v15, v225);
						v228 = bsl_r(v226, splat(4294967295u32 as u32), bsl_r(v225, v201, v195));
						v229 = and_r(v99, splat(7));
						v230 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-3))));
						v231 = v100.checked_div(8u32).unwrap_or(0);
						if ((v231 <= 1u32)) {
							v234 = { let v = words2(v228); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v241, v242) = (v234, v196);
							break 'b41;
						} else {
							'b48: {
								v236 = { let v = words2(v228); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v238 = ceq_r(v229, splat(0u32 as u32));
								v239 = any(&v238);
								if v239 {
									{ let i = words2(v230); stj_u32(v238, splat(v236 as u32), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v252 = fla(cx.fp as u64 + 47104, 4);
							{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 47104)) as *mut u32).add(4 * r), v.0[r]); } }
							(v255, v256, v257) = (v15, v229, v196);
							'l52: loop {
								'b64: {
									v258 = any(&v255);
									if v258 {
										v266 = clt_r(v256, splat(v231 as u32));
										v267 = and_r(v255, v266);
										v268 = any(&v267);
										if v268 {
											v273 = add64(splat64(v50 as u64), mul64(cat_w(v256, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v274 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v267, v256), 4);
											v275 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
											v277 = clt_r(v274, v275);
											v278 = and_r(v267, v277);
											v279 = bic_r(v267, v277);
											v280 = ld_u32(base_on(&v278, 0u64.wrapping_add((v50 as u64))), ix_on(v278, v256), 4);
											v281 = bsl_r(v278, v280, v257);
											v282 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
											v283 = bsl_r(v279, v282, v281);
											{ let i = words2(iota(0)); stj_u32(v267, v283, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v268 {
												v288 = bsl_r(v267, add_r(v256, splat(8u32 as u32)), v256);
												(v255, v256, v257) = (v267, v288, v283);
												continue 'l52;
											} else {
												v260 = v283;
												break 'b64;
											}
										} else {
											v260 = v257;
											break 'b64;
										}
									} else {
										v260 = v257;
										break 'b64;
									}
								}
								v261 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
								v262 = { let v = words2(v261); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v241, v242) = (v262, v260);
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v241 < v197)) {
							v293 = v241;
							break 'b51;
						} else {
							v293 = v197;
							break 'b51;
						}
					}
					v294 = v193.wrapping_add(v100);
					(v193, v194, v195, v196, v197) = (v294, v224, v228, v242, v293);
					continue 'l25;
				} else {
					'b36: {
						if ((v197 != 4294967295u32)) {
							v297 = cne_r(v99, splat(0u32 as u32));
							v298 = bic_r(v15, v297);
							v299 = any(&v298);
							if v299 {
								v306 = fla(cx.fp as u64 + 38912, 4);
								{ let i = words2(iota(0)); stj_u32(v298, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 38912)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v308 = fla(cx.fp as u64 + 30720, 248);
								v309 = fla(cx.fp as u64 + 38656, 4);
								v310 = i5ec23dacae0f53e6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v298, splat64(v101 as u64), v115, v118, splat(v197 as u32), v308, v309);
								v311 = fla(cx.fp as u64 + 39424, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v298, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v298, 36);
								{ let i = words2(iota(0)); stj_u32(v298, splat(0u32 as u32), |j| (((cx.fp as u64 + 39424)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v315 = fla(cx.fp as u64 + 39460, 152);
								zro(at((cx.fp as u64 + 39460), iota(0), 152), &v298, 36);
								{ let i = words2(iota(0)); stj_u32(v298, splat(0u32 as u32), |j| (((cx.fp as u64 + 39460)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v318 = fla(cx.fp as u64 + 39496, 152);
								zro(at((cx.fp as u64 + 39496), iota(0), 152), &v298, 72);
								{ let i = words2(iota(0)); stj_u64(v298, splat64(0u64 as u64), |j| (((cx.fp as u64 + 39496)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v321 = fla(cx.fp as u64 + 39568, 152);
								{ let i = words2(iota(0)); stj_u8(v298, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 39568)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v323 = fla(cx.fp as u64 + 39572, 152);
								{ let i = words2(iota(0)); stj_u32(v298, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 39572)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v325 = v175.wrapping_add(328u64);
								v326 = (words2(v310)[first(&v298)] as u32);
								v327 = i6c7c25876a3d7727(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v298, v308, v311, splat(v326 as u32), v306);
								(((v325 as u64)) as *mut u32).write_unaligned((words2(v327)[last(&v298)] as u32));
								v329 = v175.wrapping_add(320u64);
								v330 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38912)) as *const u32).add(4 * r))));
								v331 = (((cx.fp as u64 + 38912).wrapping_add(first(&v298) as u64 * 4)) as *const u32).read_unaligned();
								(((v329 as u64)) as *mut u64).write_unaligned(((v331 as u64)));
								v334 = v175.wrapping_add(332u64);
								v335 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 38656)) as *const u32).add(4 * r))));
								v336 = (((cx.fp as u64 + 38656).wrapping_add(first(&v298) as u64 * 4)) as *const u32).read_unaligned();
								(((v334 as u64)) as *mut u32).write_unaligned(v336);
								v338 = v175.wrapping_add(344u64);
								v339 = fla(cx.fp as u64 + 30888, 248);
								v340 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 248);
								v341 = (((cx.fp as u64 + 30888).wrapping_add(first(&v298) as u64 * 248)) as *const i64).read_unaligned();
								(((v338 as u64)) as *mut i64).write_unaligned(v341);
								(((v126.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v345 = orr_r(v297, v298);
								(v302, v303) = (v49, v345);
								break 'b36;
							} else {
								(v302, v303) = (v298, v297);
								break 'b36;
							}
						} else {
							(v302, v303) = (v15, v49);
							break 'b36;
						}
					}
					v304 = any(&v302);
					if v304 {
						'b50: {
							if v304 {
								(v350, v351) = (v302, splat(0u32 as u32));
								'l49: loop {
									v352 = fla(cx.fp as u64 + 30720, 36);
									sta_u32(add64(v352, mul64(cat_w(v351, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v350, splat(0u32 as u32));
									v357 = bic_r(v350, v303);
									v358 = any(&v357);
									if v358 {
										v365 = bsl_r(v357, add_r(v351, splat(1u32 as u32)), v351);
										if v358 {
											v368 = (words2(v365)[first(&v357)] as u32);
											if ((v368 < 9u32)) {
												(v350, v351) = (v357, v365);
												continue 'l49;
											} else {
												break 'b50;
											}
										} else {
											break 'b50;
										}
									} else {
										break 'b50;
									}
								}
							} else {
								break 'b50;
							}
						}
						v360 = bic_r(v302, v303);
						(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
						'l55: loop {
							'b69: {
								v392 = any(&v360);
								if v392 {
									v398 = ((v374 < v191));
									if v398 {
										'b77: {
											v401 = add_r(splat(v374 as u32), v99);
											if v392 {
												(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v375, 0u32, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391);
												'l76: loop {
													'b88: {
														v423 = clt_r(v401, splat(v191 as u32));
														v424 = and_r(v360, v423);
														v425 = bic_r(v360, v423);
														v426 = any(&v424);
														if v426 {
															v451 = bsl_r(v424, splat(420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v404);
															v455 = add_r(v451, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v401), splat(v405 as u32))));
															v458 = ld_u32((0u64.wrapping_add((v175 as u64))) as *const u8, ix_on(v424, v455), 1);
															v459 = bsl_r(v424, v458, v406);
															(v462, v463) = (v459, v451);
															break 'b88;
														} else {
															(v462, v463) = (v406, v404);
															break 'b88;
														}
													}
													'b110: {
														v464 = bsl_r(v425, splat(0u32 as u32), v462);
														v465 = fla(cx.fp as u64 + 33024, 8);
														v466 = and_r(v99, splat(7));
														v467 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-3))));
														v468 = v100.checked_div(8u32).unwrap_or(0);
														if ((v468 <= 1u32)) {
															'b107: {
																v471 = fla(cx.fp as u64 + 47104, 4);
																{ let i = words2(iota(0)); stj_u32(v360, splat(0u32 as u32), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v392 {
																	(v475, v476, v477, v478) = (v464, 1u32, v407, v408);
																	'l106: loop {
																		v479 = { let v = words2(v475); let l = words2(splat(v476 as u32)); let b = bits(&v360); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																		v480 = iota(cx.lid0 % 32);
																		v482 = cge_r(v480, splat(v476 as u32));
																		v483 = and_r(v360, v482);
																		v484 = bic_r(v360, v482);
																		v486 = bsl_r(v484, v475, bsl_r(v483, v479, v477));
																		v487 = bsl_r(v360, v486, v478);
																		v489 = cge_r(v466, splat(v476 as u32));
																		v490 = and_r(v360, v489);
																		v492 = bsl_r(v490, add_r(v475, v487), v475);
																		if v392 {
																			v514 = v476.wrapping_shl(1u32 as u32);
																			if v392 {
																				if ((v514 < 8u32)) {
																					(v475, v476, v477, v478) = (v492, v514, v486, v487);
																					continue 'l106;
																				} else {
																					(v494, v495, v496) = (v492, v486, v487);
																					break 'b107;
																				}
																			} else {
																				(v494, v495, v496) = (v492, v486, v487);
																				break 'b107;
																			}
																		} else {
																			(v494, v495, v496) = (v492, v486, v487);
																			break 'b107;
																		}
																	}
																} else {
																	(v494, v495, v496) = (v464, v407, v408);
																	break 'b107;
																}
															}
															v497 = bsl_r(v360, v494, v409);
															v498 = { let v = words2(v497); let l = words2(splat(7u32 as u32)); let b = bits(&v360); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															v499 = bsl_r(v360, v498, v410);
															{ let i = words2(iota(0)); stj_u32(v360, v499, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v501 = bsl_r(v360, v494, v411);
															v502 = fla(cx.fp as u64 + 46848, 8);
															{ let i = words2(iota(0)); stj_u32(v360, sub_r(v501, v464), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v505 = fla(cx.fp as u64 + 46852, 8);
															v506 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
															v507 = (((cx.fp as u64 + 47104).wrapping_add(first(&v360) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words2(iota(0)); stj_u32(v360, splat(v507 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v509 = fla(cx.fp as u64 + 48128, 8);
															cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v360, 8);
															(v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535) = (v495, v496, v497, v499, v501, v412, v413, v414, v415, v416, v417, v418, v419, v420);
															break 'b110;
														} else {
															if v392 {
																'b118: {
																	v541 = fla(cx.fp as u64 + 47104, 4);
																	if v392 {
																		(v544, v545, v546, v547) = (v464, 1u32, v412, v413);
																		'l117: loop {
																			v548 = { let v = words2(v544); let l = words2(splat(v545 as u32)); let b = bits(&v360); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																			v549 = iota(cx.lid0 % 32);
																			v551 = cge_r(v549, splat(v545 as u32));
																			v552 = and_r(v360, v551);
																			v553 = bic_r(v360, v551);
																			v555 = bsl_r(v553, v544, bsl_r(v552, v548, v546));
																			v556 = bsl_r(v360, v555, v547);
																			v558 = cge_r(v466, splat(v545 as u32));
																			v559 = and_r(v360, v558);
																			v561 = bsl_r(v559, add_r(v544, v556), v544);
																			if v392 {
																				v575 = v545.wrapping_shl(1u32 as u32);
																				if v392 {
																					if ((v575 < 8u32)) {
																						(v544, v545, v546, v547) = (v561, v575, v555, v556);
																						continue 'l117;
																					} else {
																						(v563, v564, v565) = (v561, v555, v556);
																						break 'b118;
																					}
																				} else {
																					(v563, v564, v565) = (v561, v555, v556);
																					break 'b118;
																				}
																			} else {
																				(v563, v564, v565) = (v561, v555, v556);
																				break 'b118;
																			}
																		}
																	} else {
																		(v563, v564, v565) = (v464, v412, v413);
																		break 'b118;
																	}
																}
																'b139: {
																	v566 = bsl_r(v360, v563, v414);
																	{ let i = words2(iota(0)); stj_u32(v360, v566, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v569 = ceq_r(v466, splat(7u32 as u32));
																	v570 = and_r(v360, v569);
																	v571 = any(&v570);
																	if v571 {
																		v585 = add64(splat64(v50 as u64), mul64(cat_w(v467, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																		v586 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
																		{ let i = words2(v467); stj_u32(v570, v586, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v468 <= 8u32)) {
																		'b161: {
																			v594 = clt_r(v466, splat(v468 as u32));
																			v595 = and_r(v360, v594);
																			v596 = bic_r(v360, v594);
																			v600 = ld_u32(base_on(&v595, 0u64.wrapping_add((v50 as u64))), ix_on(v595, v466), 4);
																			v602 = bsl_r(v596, splat(0u32 as u32), bsl_r(v595, v600, v415));
																			if v392 {
																				(v618, v619, v620, v621) = (v602, 1u32, v416, v417);
																				'l160: loop {
																					v622 = { let v = words2(v618); let l = words2(splat(v619 as u32)); let b = bits(&v360); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
																					v623 = iota(cx.lid0 % 32);
																					v625 = cge_r(v623, splat(v619 as u32));
																					v626 = and_r(v360, v625);
																					v627 = bic_r(v360, v625);
																					v629 = bsl_r(v627, v618, bsl_r(v626, v622, v620));
																					v630 = bsl_r(v360, v629, v621);
																					v632 = cge_r(v466, splat(v619 as u32));
																					v633 = and_r(v360, v632);
																					v635 = bsl_r(v633, add_r(v618, v630), v618);
																					if v392 {
																						v657 = v619.wrapping_shl(1u32 as u32);
																						if v392 {
																							if ((v657 < 8u32)) {
																								(v618, v619, v620, v621) = (v635, v657, v629, v630);
																								continue 'l160;
																							} else {
																								(v637, v638, v639) = (v635, v629, v630);
																								break 'b161;
																							}
																						} else {
																							(v637, v638, v639) = (v635, v629, v630);
																							break 'b161;
																						}
																					} else {
																						(v637, v638, v639) = (v635, v629, v630);
																						break 'b161;
																					}
																				}
																			} else {
																				(v637, v638, v639) = (v602, v416, v417);
																				break 'b161;
																			}
																		}
																		v640 = bsl_r(v360, v637, v418);
																		v641 = fla(cx.fp as u64 + 46848, 8);
																		v642 = sub_r(v640, v602);
																		v644 = { let v = words2(v642); let l = words2(and_r(v467, splat(7u32 as u32))); let b = bits(&v360); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																		v645 = bsl_r(v360, v644, v419);
																		v646 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
																		{ let i = words2(iota(0)); stj_u32(v360, sub_r(add_r(v645, v646), v464), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v650 = fla(cx.fp as u64 + 46852, 8);
																		v651 = { let v = words2(v640); let l = words2(splat(7u32 as u32)); let b = bits(&v360); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
																		v652 = bsl_r(v360, v651, v420);
																		{ let i = words2(iota(0)); stj_u32(v360, v652, |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v607, v608, v609, v610, v611, v612) = (v602, v638, v639, v640, v645, v652);
																		break 'b167;
																	} else {
																		'b164: {
																			v604 = and_r(v360, v129);
																			v605 = any(&v604);
																			if v605 {
																				'b170: {
																					if v605 {
																						if ((0u32 < v468)) {
																							(v684, v685) = (0u32, 0u32);
																							'l173: loop {
																								v688 = v50.wrapping_add((((v684 as u64)).wrapping_mul(4u64)));
																								v689 = (((v688 as u64)) as *const u32).read_unaligned();
																								(((v688 as u64)) as *mut u32).write_unaligned(v685);
																								v691 = v685.wrapping_add(v689);
																								if v605 {
																									v704 = v684.wrapping_add(1u32);
																									if v605 {
																										if ((v704 < v468)) {
																											(v684, v685) = (v704, v691);
																											continue 'l173;
																										} else {
																											v693 = v691;
																											break 'b170;
																										}
																									} else {
																										v693 = v691;
																										break 'b170;
																									}
																								} else {
																									v693 = v691;
																									break 'b170;
																								}
																							}
																						} else {
																							v693 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v693 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v50.wrapping_add((((v468 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v693);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v668 = fla(cx.fp as u64 + 46848, 8);
																		v672 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v360, v467), 4);
																		v673 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(4 * r))));
																		{ let i = words2(iota(0)); stj_u32(v360, sub_r(add_r(v672, v673), v464), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v677 = fla(cx.fp as u64 + 46852, 8);
																		v681 = (((v50.wrapping_add((((v468 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words2(iota(0)); stj_u32(v360, splat(v681 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v607, v608, v609, v610, v611, v612) = (v415, v416, v417, v418, v419, v420);
																		break 'b167;
																	}
																}
																v614 = fla(cx.fp as u64 + 46848, 8);
																v615 = fla(cx.fp as u64 + 48128, 8);
																cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v360, 8);
																(v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535) = (v407, v408, v409, v410, v411, v564, v565, v566, v607, v608, v609, v610, v611, v612);
																break 'b110;
															} else {
																(v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535) = (v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420);
																break 'b110;
															}
														}
													}
													'b133: {
														v536 = fla(cx.fp as u64 + 48128, 8);
														v537 = fla(cx.fp as u64 + 33280, 8);
														cpy(at((cx.fp as u64 + 33280), iota(0), 8), at((cx.fp as u64 + 48128), iota(0), 8), &v360, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 33280), iota(0), 8), &v360, 8);
														if v426 {
															v715 = bsl_r(v424, splat(420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v421);
															v719 = add_r(v715, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v401), splat(v405 as u32))));
															v721 = add64(splat64(v175 as u64), cat_w(v719, R([vdupq_n_u32(0); 2])));
															v722 = fla(cx.fp as u64 + 30720, 36);
															v724 = ((v405 as u64)).wrapping_mul(4u64);
															v726 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v724 as u64))) as *const u8, iota(0), 36);
															v727 = ld_u32(((cx.fp as u64 + 33024)) as *const u8, iota(0), 8);
															{ let i = words2(v719); stj_u32(v424, add_r(v726, v727), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v732 = v715;
															break 'b133;
														} else {
															v732 = v421;
															break 'b133;
														}
													}
													v733 = fla(cx.fp as u64 + 30720, 36);
													v735 = ((v405 as u64)).wrapping_mul(4u64);
													v736 = add64(v733, splat64(v735 as u64));
													v737 = fla(cx.fp as u64 + 33028, 8);
													v738 = ld_u32(((cx.fp as u64 + 33028)) as *const u8, iota(0), 8);
													v739 = (((cx.fp as u64 + 33028).wrapping_add(first(&v360) as u64 * 8)) as *const u32).read_unaligned();
													v740 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v735 as u64))) as *const u8, iota(0), 36);
													{ let i = words2(iota(0)); stj_u32(v360, add_r(v740, splat(v739 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v735 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
													if v392 {
														v744 = v405.wrapping_add(1u32);
														if v392 {
															if ((v744 < 9u32)) {
																(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v463, v744, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
																continue 'l76;
															} else {
																(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v463, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
																break 'b77;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v463, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
															break 'b77;
														}
													} else {
														(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v463, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
														break 'b77;
													}
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391);
												break 'b77;
											}
										}
										if v392 {
											v752 = v374.wrapping_add(v100);
											(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391) = (v752, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444);
											continue 'l55;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							'b80: {
								v394 = and_r(v360, v129);
								v395 = any(&v394);
								if v395 {
									'b86: {
										if v395 {
											(v759, v760, v761, v762, v763, v764) = (v394, splat(0u32 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v765 = fla(cx.fp as u64 + 30720, 36);
													v768 = add64(v765, mul64(cat_w(v760, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v769 = lda_u32(v768, v759);
													v771 = (words2(ceq_r(v769, splat(0u32 as u32)))[first(&v759)] != 0);
													if v771 {
														v781 = bsl_r(v759, splat(0u32 as u32), v761);
														v795 = v781;
														break 'b95;
													} else {
														v783 = (words2(v760)[first(&v759)] as u32);
														v788 = (((base_on(&v759, (v115.wrapping_add((((4u32.wrapping_add(v783) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v789 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v759, v101, v788);
														v790 = lda_u32(v768, v759);
														v791 = (words2(v790)[first(&v759)] as u32);
														v792 = iaef0e73fc654889b(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v759, splat64(v789 as u64), v791);
														v793 = bsl_r(v759, v792, v761);
														v795 = v793;
														break 'b95;
													}
												}
												v796 = (words2(v760)[first(&v759)] as u32);
												if any(&v759) { (((v51.wrapping_add((((v796 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words2(v795)[last(&v759)] as u32)); }
												v804 = v175.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v796)) as u64)));
												v806 = ceq_r(v795, splat(4294967295u32 as u32));
												v807 = and_r(v759, v806);
												v808 = bic_r(v759, v806);
												v809 = bsl_r(v807, splat(4294967295u32 as u32), v762);
												v810 = lda_u32(v768, v808);
												v812 = bsl_r(v808, add_r(v795, v810), v809);
												if any(&v759) { (((v804 as u64)) as *mut u32).write_unaligned((words2(v812)[last(&v759)] as u32)); }
												v814 = bsl_r(v807, splat(0u32 as u32), v763);
												v815 = lda_u32(v768, v808);
												v816 = bsl_r(v808, v815, v814);
												v818 = bsl_r(v759, add_r(v764, v816), v764);
												v819 = bic_r(v759, v303);
												v820 = any(&v819);
												if v820 {
													v823 = bsl_r(v819, add_r(v760, splat(1u32 as u32)), v760);
													if v820 {
														v826 = (words2(v823)[first(&v819)] as u32);
														if ((v826 < 9u32)) {
															(v759, v760, v761, v762, v763, v764) = (v819, v823, v795, v812, v816, v818);
															continue 'l85;
														} else {
															v773 = v818;
															break 'b86;
														}
													} else {
														v773 = v818;
														break 'b86;
													}
												} else {
													v773 = v818;
													break 'b86;
												}
											}
										} else {
											v773 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v774 = bic_r(v394, v303);
									v775 = v175.wrapping_add(336u64);
									if any(&v774) { (((v775 as u64)) as *mut u64).write_unaligned((l64(cat_w(v773, R([vdupq_n_u32(0); 2])))[last(&v774)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v832, v833, v834, v835, v836) = (v360, v99, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
							'l87: loop {
								v837 = any(&v832);
								if v837 {
									v840 = clt_r(v833, splat(v191 as u32));
									v841 = and_r(v832, v840);
									v842 = any(&v841);
									if v842 {
										'b114: {
											if v842 {
												(v847, v848, v849, v850, v851) = (v841, v834, splat(0u32 as u32), v835, v836);
												'l113: loop {
													'b134: {
														v854 = 420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
														v855 = bsl_r(v847, splat(v854 as u32), v848);
														v858 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v833), v849));
														v859 = add_r(v855, v858);
														v861 = add64(splat64(v175 as u64), cat_w(v859, R([vdupq_n_u32(0); 2])));
														v862 = (words2(v849)[first(&v847)] as u32);
														v865 = v51.wrapping_add((((v862 as u64)).wrapping_mul(4u64)));
														v866 = (((base_on(&v847, (v865 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v866 == 4294967295u32)) {
															v877 = bsl_r(v847, splat(4294967295u32 as u32), v850);
															(v888, v889) = (v877, v851);
															break 'b134;
														} else {
															v879 = (((base_on(&v847, (v865 as u64)) as u64)) as *const u32).read_unaligned();
															v880 = bsl_r(v847, splat(v854 as u32), v851);
															v881 = add_r(v880, v858);
															v884 = ld_u32(base_on(&v847, 0u64.wrapping_add((v175 as u64))), ix_on(v847, v881), 1);
															v886 = bsl_r(v847, add_r(splat(v879 as u32), v884), v850);
															(v888, v889) = (v886, v880);
															break 'b134;
														}
													}
													{ let i = words2(v859); stj_u32(v847, v888, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v891 = bic_r(v847, v303);
													v892 = any(&v891);
													if v892 {
														v895 = bsl_r(v891, add_r(v849, splat(1u32 as u32)), v849);
														if v892 {
															v898 = (words2(v895)[first(&v891)] as u32);
															if ((v898 < 9u32)) {
																(v847, v848, v849, v850, v851) = (v891, v855, v895, v888, v889);
																continue 'l113;
															} else {
																(v869, v870, v871) = (v855, v888, v889);
																break 'b114;
															}
														} else {
															(v869, v870, v871) = (v855, v888, v889);
															break 'b114;
														}
													} else {
														(v869, v870, v871) = (v855, v888, v889);
														break 'b114;
													}
												}
											} else {
												(v869, v870, v871) = (v834, v835, v836);
												break 'b114;
											}
										}
										v872 = bic_r(v841, v303);
										v873 = any(&v872);
										if v873 {
											v905 = bsl_r(v872, add_r(v833, splat(v100 as u32)), v833);
											(v832, v833, v834, v835, v836) = (v872, v905, v869, v870, v871);
											continue 'l87;
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `k0_pass_count_items_n`, called.
pub(super) unsafe fn ib3c49887246f0c23(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn ib3e2c9c208c8fbb3(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: u32;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: bool;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a3)[first(&v4)] as u64);
		v22 = eq64(a3, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v28 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v29 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v28 as u32));
				v31 = lda_u32(add64(v29, splat64(352u64 as u64)), v4);
				v32 = cne_r(v31, splat(0u32 as u32));
				v33 = v32;
				v34 = and_r(v4, v33);
				v36 = lda_u32(add64(v29, splat64(356u64 as u64)), v34);
				v38 = and_r(v32, ceq_r(v36, splat(0u32 as u32)));
				v39 = v38;
				v40 = and_r(v4, v39);
				v42 = lda_u32(add64(v29, splat64(364u64 as u64)), v40);
				v44 = and_r(v38, ceq_r(v42, splat(1u32 as u32)));
				v45 = (((a2 as u64)) as *const u32).read_unaligned();
				v46 = (v45 == 4u32);
				if v46 {
					v54 = v44;
					break 'b6;
				} else {
					v54 = splat(if v46 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v55 = v54;
				v56 = and_r(v4, v55);
				v57 = bic_r(v4, v55);
				v58 = any(&v56);
				if v58 {
					v61 = lda_u32(add64(v29, splat64(320u64 as u64)), v56);
					v64 = v61;
					break 'b9;
				} else {
					v64 = splat(v15 as u32);
					break 'b9;
				}
			}
			v65 = bsl_r(v57, splat(0u32 as u32), v64);
			v50 = v65;
			break 'b5;
		} else {
			v48 = iaede6246965e1025(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2, v20, a4, a5);
			v50 = splat(v48 as u32);
			break 'b5;
		}
	}
	return v50;
}

/// `enc_cost`, called.
pub(super) unsafe fn ib4327c30f88ac589(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `merge_segments_items`'s chunk of every lane.
pub(super) unsafe fn ib440299aeda000ed(cx: Cx) {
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
	i98c287fb861cd967(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_count_items_inner`, called.
pub(super) unsafe fn ib4713111501a687a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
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
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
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
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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

/// `k0_pass_place_items_inner`, called.
pub(super) unsafe fn ib4981bd228ee2cd2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i56e6e22961968776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `consolidate_digests`'s chunk of every lane.
pub(super) unsafe fn ib4c23e896607b6ee(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<2>;
	let mut v183: R<4>;
	let mut v187: R<4>;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<4>;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: u32;
	let mut v284: R<4>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v308: R<4>;
	let mut v309: u32;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v317: R<2>;
	let mut v320: R<4>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v335: u32;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: u64;
	let mut v363: R<4>;
	let mut v364: u64;
	let mut v365: R<4>;
	let mut v339: u32;
	let mut v344: u32;
	let mut v346: u64;
	let mut v350: u32;
	let mut v352: u64;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: u64;
	let mut v360: u32;
	let mut v367: R<4>;
	let mut v371: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<2>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v51 = 0u64;
		v55 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v95 = (cx.fp as u64 + 71680);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v15, v13, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v15, v13, v98);
			v106 = v11.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v12.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v14.wrapping_add(v115);
			v117 = v15.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v42.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words2(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words2(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v164 = fla(cx.fp as u64 + 29184, 216);
				v165 = fla(cx.fp as u64 + 36096, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v92, v106, v109, true);
				v167 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v170 = fla(cx.fp as u64 + 43008, 64);
				v171 = v106.wrapping_add(4u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v92, v172);
				v174 = fla(cx.fp as u64 + 29396, 216);
				v175 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v176 = fla(cx.fp as u64 + 45056, 64);
				v178 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v179 = bic_r(v9, v178);
				v180 = any(&v179);
				if v180 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, splat64(v173 as u64), v175);
					v183 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v173, v175);
					v187 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v191 = (((v171 as u64)) as *const u32).read_unaligned();
				v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v92, v191);
				v193 = fla(cx.fp as u64 + 47360, 104);
				v195 = (((v106.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v196 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v92, v195);
				v197 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v199 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v201 = lda_u32(add64(v199, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v202 = fla(cx.fp as u64 + 50688, 104);
				v204 = splat(if ((v196 == v196)) { u32::MAX } else { 0 });
				v205 = bic_r(v9, v204);
				v206 = (l64(v164)[first(&v9)] as u64);
				v208 = eq64(v164, splat64(v206 as u64));
				v209 = bic_r(v9, v208);
				v210 = orr_r(v205, v209);
				v211 = any(&v210);
				if v211 {
					i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, splat64(v196 as u64), v164, v201);
					v214 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v196, v206, v201);
					v218 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v9, 104);
			v222 = fla(cx.fp as u64 + 54784, 216);
			cpy(at((cx.fp as u64 + 54784), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v9, 216);
			v224 = fla(cx.fp as u64 + 61696, 64);
			cpy(at((cx.fp as u64 + 61696), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
			v226 = fla(cx.fp as u64 + 63744, 104);
			cpy(at((cx.fp as u64 + 63744), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v9, 104);
			v228 = fla(cx.fp as u64 + 71168, 64);
			cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 61696), iota(0), 64), &v9, 64);
			v230 = ld_u64(((cx.fp as u64 + 71168)) as *const u8, iota(0), 64);
			v232 = lda_u32(add64(v230, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
			(v234, v235, v236, v237, v238, v239) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
			'l32: loop {
				'b35: {
					v242 = add_r(splat(v118.wrapping_mul(64u32).wrapping_add(v234) as u32), v90);
					v244 = clt_r(add_r(splat(v234 as u32), v90), splat(64u32 as u32));
					v247 = and_r(v244, clt_r(v242, v232));
					v248 = any(&v247);
					if v248 {
						v250 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 64);
						v251 = fla(cx.fp as u64 + 61732, 64);
						v252 = ld_u32(((cx.fp as u64 + 61732)) as *const u8, iota(0), 64);
						v253 = mul_r(splat(4u32 as u32), v242);
						v257 = lda_u32(add64(v250, cat_w(add_r(v252, v253), R([vdupq_n_u32(0); 2]))), v247);
						v258 = icb72ea07adad3ea6(Cx { fp: cx.fp.wrapping_add(71168), ..cx }, v247, v222, v257);
						v259 = bsl_w(v247, v258, splat64(0u64 as u64));
						v260 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 64);
						v261 = fla(cx.fp as u64 + 61736, 64);
						v262 = ld_u32(((cx.fp as u64 + 61736)) as *const u8, iota(0), 64);
						v266 = lda_u32(add64(v260, cat_w(add_r(v262, v253), R([vdupq_n_u32(0); 2]))), v247);
						v268 = ceq_r(v266, splat(1u32 as u32));
						v269 = and_r(v247, v268);
						v270 = bic_r(v247, v268);
						v271 = bsl_w(v269, v259, v235);
						v273 = bsl_w(v270, sub64(splat64(0u64 as u64), v259), v271);
						v274 = bsl_w(v247, v273, splat64(0u64 as u64));
						(v277, v278) = (v274, v273);
						break 'b35;
					} else {
						(v277, v278) = (splat64(0u64 as u64), v235);
						break 'b35;
					}
				}
				v279 = fla(cx.fp as u64 + 69632, 16);
				v280 = and_r(v90, splat(7));
				v281 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
				v282 = v91.checked_div(8u32).unwrap_or(0);
				(v284, v285, v286, v287) = (v277, 1u32, v236, v237);
				'l36: loop {
					v288 = lo::<2, 4>(v284);
					v289 = { let v = words2(v288); let l = words2(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v290 = iota(cx.lid0 % 32);
					v292 = cge_r(v290, splat(v285 as u32));
					v293 = bic_r(v9, v292);
					v295 = bsl_r(v293, v288, bsl_r(v292, v289, v286));
					v297 = lo::<2, 4>(shr64(v284, (32u64 as u32) % 64));
					v298 = { let v = words2(v297); let l = words2(splat(v285 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
					v300 = bsl_r(v293, v297, bsl_r(v292, v298, v287));
					v302 = shl64(cat_w(v300, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
					v304 = orr_r(v302, cat_w(v295, R([vdupq_n_u32(0); 2])));
					v306 = cge_r(v280, splat(v285 as u32));
					v308 = bsl_w(v306, add64(v284, v304), v284);
					v309 = v285.wrapping_shl(1u32 as u32);
					if ((v309 < 8u32)) {
						(v284, v285, v286, v287) = (v308, v309, v295, v300);
						continue 'l36;
					} else {
						'b41: {
							v314 = ceq_r(v280, splat(7u32 as u32));
							v315 = any(&v314);
							if v315 {
								v317 = mul_r(splat(2u32 as u32), v281);
								v320 = add64(splat64(v43 as u64), mul64(cat_w(v317, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v317); stj_u32(v314, (lo::<2, 4>(v308)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v323 = add_r(v317, splat(1u32 as u32));
								v326 = add64(splat64(v43 as u64), mul64(cat_w(v323, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								{ let i = words2(v323); stj_u32(v314, (lo::<2, 4>(shr64(v308, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v282)) {
								(v335, v336, v337, v338) = (0u32, v238, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v339 = 2u32.wrapping_mul(v335);
									v344 = (((v43.wrapping_add((((v339.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v346 = ((v344 as u64)).wrapping_shl(32u64 as u32);
									v350 = (((v43.wrapping_add((((v339 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v352 = (v346 | ((v350 as u64)));
									v354 = clt_r(splat(v335 as u32), v281);
									v355 = bic_r(v9, v354);
									v357 = bsl_w(v355, splat64(0u64 as u64), bsl_w(v354, splat64(v352 as u64), v336));
									v358 = add64(v337, v357);
									v359 = v338.wrapping_add(v352);
									v360 = v335.wrapping_add(1u32);
									if ((v360 < v282)) {
										(v335, v336, v337, v338) = (v360, v357, v358, v359);
										continue 'l44;
									} else {
										(v363, v364, v365) = (v358, v359, v357);
										break 'b45;
									}
								}
							} else {
								(v363, v364, v365) = (splat64(0u64 as u64), 0u64, v238);
								break 'b45;
							}
						}
						'b50: {
							v367 = fla(cx.fp as u64 + 73728, 16);
							{ let i = words2(iota(0)); stjf_u64(sub64(add64(v363, v308), v277), |j| (((cx.fp as u64 + 73728)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v371 = fla(cx.fp as u64 + 73736, 16);
							{ let i = words2(iota(0)); stjf_u64(splat64(v364 as u64), |j| (((cx.fp as u64 + 73736)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v373 = fla(cx.fp as u64 + 74240, 16);
							cpy(at((cx.fp as u64 + 74240), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v9, 16);
							v375 = fla(cx.fp as u64 + 70144, 16);
							cpy(at((cx.fp as u64 + 70144), iota(0), 16), at((cx.fp as u64 + 74240), iota(0), 16), &v9, 16);
							cpy(at((cx.fp as u64 + 69632), iota(0), 16), at((cx.fp as u64 + 70144), iota(0), 16), &v9, 16);
							if v248 {
								v383 = ld_u64(((cx.fp as u64 + 63744)) as *const u8, iota(0), 104);
								v384 = fla(cx.fp as u64 + 63752, 104);
								v385 = ld_u32(((cx.fp as u64 + 63752)) as *const u8, iota(0), 104);
								v389 = add64(v383, cat_w(add_r(v385, mul_r(splat(8u32 as u32), v242)), R([vdupq_n_u32(0); 2])));
								v390 = ld_u64(((cx.fp as u64 + 69632)) as *const u8, iota(0), 16);
								sta_u64(v389, v247, add64(splat64(v239 as u64), v390));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v395 = fla(cx.fp as u64 + 69640, 16);
						v396 = ld_u64(((cx.fp as u64 + 69640)) as *const u8, iota(0), 16);
						v397 = (((cx.fp as u64 + 69640).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v398 = v239.wrapping_add(v397);
						v399 = v234.wrapping_add(v91);
						if ((v399 < 64u32)) {
							(v234, v235, v236, v237, v238, v239) = (v399, v278, v295, v300, v365, v398);
							continue 'l32;
						} else {
							if v121 {
								v404 = ld_u64(((cx.fp as u64 + 63744)) as *const u8, iota(0), 104);
								v405 = fla(cx.fp as u64 + 63756, 104);
								v406 = ld_u32(((cx.fp as u64 + 63756)) as *const u8, iota(0), 104);
								sta_u64(add64(v404, cat_w(add_r(v406, splat(8u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 2]))), v120, splat64(v398 as u64));
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn ib4e53be7f67813ad(cx: Cx, k: R<2>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `due_to_merge`, called.
pub(super) unsafe fn ib51baa675c0d13a2(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(a2 as u32), v6, splat(1u32 as u32));
			'l3: loop {
				v27 = any(&v22);
				if v27 {
					v30 = cne_r(v23, splat(4294967295u32 as u32));
					v31 = and_r(v22, v30);
					v32 = any(&v31);
					if v32 {
						v35 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v23);
						v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v31);
						v39 = lda_u32(add64(v35, splat64(364u64 as u64)), v31);
						v40 = add_r(v37, v39);
						v43 = cle_r(v24, R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-1)))));
						v44 = and_r(v31, v43);
						v45 = orr_r(v25, v44);
						v46 = bic_r(v31, v45);
						v47 = any(&v46);
						if v47 {
							'b13: {
								v51 = bsl_r(v46, add_r(v24, v40), v24);
								v53 = bsl_r(v46, add_r(v26, splat(1u32 as u32)), v26);
								v54 = fla(cx.fp as u64 + 7424, 80);
								v55 = (l64(a0)[first(&v46)] as u64);
								v57 = eq64(a0, splat64(v55 as u64));
								v58 = bic_r(v46, v57);
								v59 = any(&v58);
								if v59 {
									iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, v23);
									v63 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								} else {
									ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, v55, v23);
									v67 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								}
							}
							v71 = ld_u32(((cx.fp as u64 + 7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v72 = bsl_r(v46, v71, v23);
							(v22, v23, v24, v25, v26) = (v46, v72, v51, v45, v53);
							continue 'l3;
						} else {
							(v22, v23, v24, v25, v26) = (v46, v23, v24, v45, v26);
							continue 'l3;
						}
					} else {
						v20 = v26;
						break 'b4;
					}
				} else {
					v20 = v26;
					break 'b4;
				}
			}
		} else {
			v18 = i97bbb4a8f6e76964(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `state_count`, called.
pub(super) unsafe fn ib522ffeda23ac11f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v17: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	(v11, v12, v13, v14) = (v1, a1, splat(if v9 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v15 = any(&v11);
			if v15 {
				v21 = cne_r(v12, splat(4294967295u32 as u32));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b11: {
						v26 = fla(cx.fp as u64 + 6912, 80);
						v27 = fla(cx.fp as u64 + 9472, 80);
						ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, v12);
						v29 = fla(cx.fp as u64 + 22016, 80);
						cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v22, 80);
						cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v22, 80);
						v32 = fla(cx.fp as u64 + 6976, 80);
						v33 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v35 = ceq_r(v33, R([vdupq_n_u32(0); 2]));
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = fla(cx.fp as u64 + 12032, 4);
								v41 = fla(cx.fp as u64 + 12288, 4);
								v42 = i9a33779bafd891d1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v26, a2, v40, v41);
								v43 = v42;
								v44 = and_r(v36, v43);
								v45 = any(&v44);
								if v45 {
									v55 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
									v56 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 12032)) as *const u32).add(4 * r))));
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 12288)) as *const u32).add(4 * r))));
									v58 = i1a3ab3f0b97c056a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, v55, v56, v57, a3, splat64(a4 as u64));
									v59 = bsl_r(v44, v58, v42);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v42;
									break 'b12;
								}
							}
							v63 = bsl_r(v36, v62, v13);
							v64 = orr_r(v14, v36);
							(v48, v49) = (v64, v63);
							break 'b11;
						} else {
							(v48, v49) = (v14, v13);
							break 'b11;
						}
					}
					v50 = bic_r(v22, v48);
					v51 = fla(cx.fp as u64 + 6964, 80);
					v52 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
					v53 = bsl_r(v50, v52, v12);
					(v11, v12, v13, v14) = (v50, v53, v49, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = bic_r(v1, v14);
		return bsl_r(v17, splat(if false { u32::MAX } else { 0 }), v13);
	}
}

/// `clif_t_ld`, called.
pub(super) unsafe fn ib52e7911f7a7e42a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn ib52f4a3264e78c49(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i765e7fb11197545e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i3d8917cfaee6224f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

