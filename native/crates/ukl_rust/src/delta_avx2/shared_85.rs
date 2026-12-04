//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6d4d9f88fd798d9(cx: Cx) {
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
	i4820c7f347eba933(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if76c5c0243acb744(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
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

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if786ae1ddacda9ed(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i2afe55a85823b062(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i4f169dd64072348a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `delta_guard_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7fbcb8daec84afc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<1>) {
	let mut v5: R<1>;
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
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v108: R<1>;
	let mut v123: R<2>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v147: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
		v80 = (cx.fp as u64 + 38400);
		cpy(at((cx.fp as u64 + 13312), iota(0), 176), [(v80 as u64); 8], &v74, 176);
		cpy(at((cx.fp as u64 + 7680), iota(0), 176), at((cx.fp as u64 + 13312), iota(0), 176), &v74, 176);
		v83 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, v77, splat(v48 as u32));
		v84 = fla(cx.fp as u64 + 19200, 32);
		zro(at((cx.fp as u64 + 19200), iota(0), 32), &v74, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v50 as u32), |j| (((cx.fp as u64 + 19200)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v87 = fla(cx.fp as u64 + 19204, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v52 as u32), |j| (((cx.fp as u64 + 19204)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v89 = fla(cx.fp as u64 + 19208, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v54 as u32), |j| (((cx.fp as u64 + 19208)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v91 = fla(cx.fp as u64 + 19212, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v56 as u32), |j| (((cx.fp as u64 + 19212)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v93 = fla(cx.fp as u64 + 19216, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v58 as u32), |j| (((cx.fp as u64 + 19216)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 19220, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v60 as u32), |j| (((cx.fp as u64 + 19220)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v97 = fla(cx.fp as u64 + 19224, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v62 as u32), |j| (((cx.fp as u64 + 19224)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 19228, 32);
		{ let i = words1(iota(0)); stj_u32(v74, splat(v64 as u32), |j| (((cx.fp as u64 + 19228)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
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
						v127 = lda_u32(add64(v84, mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v119);
						v131 = lda_u32(add64(v123, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 1]))), v119);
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

/// `clif_f16_columns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if805c62db663345c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if82a9e7aaae97666(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v18)) as u32), a4), 1u32);
		v23 = lo::<1, 2>(v22);
		v25 = cne_r(v23, splat(255u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i344d9ba1bc5aec21(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, a6, a7);
			v30 = bsl_r(v26, v29, v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if82ff4c1c15c347c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v138: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v186: R<1>;
	let mut v193: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v287: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(v40, v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v62, v28, a2, v40);
								v70 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v40))));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i01de2ca87a943af4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v138 = bsl_r(v100, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v138, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v141 = fla(cx.fp as u64 + 11520, 368);
					v142 = fla(cx.fp as u64 + 23296, 368);
					ife05b11b020a3d47(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, a0, a5);
					v144 = fla(cx.fp as u64 + 55296, 368);
					cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 55296), iota(0), 368), &v32, 368);
					cpy(at((cx.fp as u64 + 11520), iota(0), 368), at((cx.fp as u64 + 23296), iota(0), 368), &v32, 368);
					v147 = fla(cx.fp as u64 + 11824, 368);
					{ let i = words1(iota(0)); stj_u32(v32, v48, |j| (((cx.fp as u64 + 11824)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v149 = fla(cx.fp as u64 + 11800, 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11800)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v155 = fla(cx.fp as u64 + 11784, 368);
					{ let i = words1(iota(0)); stj_u64(v32, v51, |j| (((cx.fp as u64 + 11784)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v157 = fla(cx.fp as u64 + 11792, 368);
					{ let i = words1(iota(0)); stj_u64(v32, v52, |j| (((cx.fp as u64 + 11792)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v159 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, v141);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a1, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(v191, v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v214 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v191))));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i01de2ca87a943af4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v220, a0, v28, a2, a5, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i01de2ca87a943af4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v220, a0, v28, a2, a5, v163, and_r(R(core::array::from_fn(|r| vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i01de2ca87a943af4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v244, a0, v28, a2, a5, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i01de2ca87a943af4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v276, a0, v28, a2, a5, v163, v191);
																			v281 = i01de2ca87a943af4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v276, a0, v28, a2, a3, a4, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v287 = bsl_r(v250, add_r(v191, splat(1u32 as u32)), v191);
																(v190, v191, v192) = (v250, v287, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v290 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v187, v141);
										v291 = bsl_r(v187, v290, v163);
										(v162, v163, v164) = (v187, v291, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if86a460cdebdf515(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = any(&v14);
	if v15 {
		'b5: {
			v19 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			if ((v20 != 0u32)) {
				v27 = a5;
				break 'b5;
			} else {
				v27 = a4;
				break 'b5;
			}
		}
		'b8: {
			v28 = (((v19 as u64)) as *const u32).read_unaligned();
			if ((v28 != 0u32)) {
				v33 = a4;
				break 'b8;
			} else {
				v33 = a5;
				break 'b8;
			}
		}
		v36 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		v37 = ia14575a2235004a9(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v27, a6, v36, a7);
		v39 = add_r(splat(v33 as u32), mul_r(splat(4u32 as u32), v37));
		v41 = add64(splat64(a3 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
		v43 = add_r(splat(v27 as u32), mul_r(splat(4u32 as u32), a7));
		v46 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v43), 1);
		{ let i = words1(v39); stj_u32(v0, v46, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		ic0b17bcf2ecd56fb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `rr_string`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if87a5334ca6dbe01(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 768, 24);
		v12 = fla(cx.fp as u64 + 1536, 24);
		i29e2361250ad808e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
		v14 = fla(cx.fp as u64 + 5120, 24);
		cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v2, 24);
		v17 = i08665a1ef45f22f5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v19 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(46u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = fla(cx.fp as u64 + 780, 24);
		v23 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
		v24 = fla(cx.fp as u64 + 776, 24);
		v25 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
		v28 = orr_r(v19, clt_r(sub_r(v23, v25), splat(2u32 as u32)));
		v29 = v28;
		v30 = bic_r(v2, v29);
		v31 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
		v32 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
		v35 = lda_u8(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v30);
		v38 = orr_r(v28, cne_r(v35, splat((34i64 as i32) as u32)));
		v39 = v38;
		v40 = bic_r(v2, v39);
		v41 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
		v42 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v41, cat_w(sub_r(v42, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v40);
		v50 = orr_r(v38, cne_r(v46, splat((34i64 as i32) as u32)));
		v51 = and_r(v2, v50);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = fla(cx.fp as u64 + 2304, 24);
			zro(at((cx.fp as u64 + 2304), iota(0), 24), &v52, 24);
			v57 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u64(v52, v57, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla(cx.fp as u64 + 2312, 24);
			v60 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, add_r(v60, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v63 = fla(cx.fp as u64 + 2316, 24);
			v64 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, sub_r(v64, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v67 = fla(cx.fp as u64 + 2320, 24);
			{ let i = words1(iota(0)); stj_u8(v52, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			{ let f = at((cx.fp as u64 + 2304), iota(0), 24); core::ptr::copy(f[first(&v52)] as *const u8, (a2 as u64) as *mut u8, 24); }
			v70 = i34cd1250426facc6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v52, v55);
			v71 = bsl_r(v52, v70, splat(if false { u32::MAX } else { 0 }));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v74;
}

/// `drop_parts_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8ef1f120c1551e5(cx: Cx) {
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
	i18bfff196f61e725(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if91ad106f2712ef4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let b = bits(&v0); let x = (a2 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(((a1 as u64))) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
	return v6;
}

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if925a1092943314a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v66: u32;
	v0 = k;
	v19 = (l64(a3)[first(&v0)] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b6: {
			if ((0u32 < a4)) {
				v29 = 0u32;
				'l5: loop {
					v30 = v29.wrapping_mul(776u32);
					v31 = add_r(a2, splat(v30 as u32));
					v32 = add_r(v31, splat(0u32 as u32));
					v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
					v37 = add64(a3, splat64((((v29 as u64)).wrapping_mul(4u64)) as u64));
					v38 = lda_u32(v37, v0);
					{ let i = words1(v32); stj_u32(v0, and_r(v38, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v41 = add_r(v31, splat(4u32 as u32));
					v43 = add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
					v44 = lda_u32(v37, v0);
					v46 = ceq_r(v44, splat(65540u32 as u32));
					v47 = bic_r(v0, v46);
					{ let i = words1(v41); stj_u32(v0, bsl_r(v47, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v51 = any(&v0);
					if v51 {
						v66 = v29.wrapping_add(1u32);
						if v51 {
							if ((v66 < a4)) {
								v29 = v66;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v53 = add_r(a1, splat(8u32 as u32));
		{ let i = words1(v53); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v57 = add_r(a1, splat(20u32 as u32));
		{ let i = words1(v57); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
		return ;
	} else {
		i618fc63274832862(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, a2, v19, a4, a5);
		return ;
	}
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92891b972ae0660(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	v1 = k;
	v13 = fla(cx.fp as u64 + 2816, 8);
	zro(at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words1(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 2820, 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 1]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla(cx.fp as u64 + 3584, 8);
	cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = i40c7d0fa8cbaad38(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v54, (lo::<1, 2>(v57))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = i13534b90398b1d89(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v62, (lo::<1, 2>(v64))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9352e0f58893e3a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `runs_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if93e26babfb0d99b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v124: u64;
	let mut v179: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v215: u32;
	let mut v298: u64;
	let mut v300: R<1>;
	let mut v164: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: u8;
	let mut v223: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v304: R<2>;
	let mut v305: u64;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v317: R<1>;
	let mut v234: R<1>;
	let mut v240: R<1>;
	let mut v238: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: u64;
	let mut v250: u64;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: R<1>;
	let mut v260: u64;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v277: R<1>;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: R<1>;
	let mut v290: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = id56fd7e828030437(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i0b1f1729506d293d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, splat64(a0 as u64), sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, splat64(a0 as u64), a1, splat(v119 as u32));
											v144 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words1(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					v173 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v174 = and_r(v18, v173);
					v175 = any(&v174);
					if v175 {
						v179 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v175 {
							if ((0u32 < v179)) {
								v215 = 0u32;
								'l36: loop {
									'b44: {
										v216 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v174, splat64(a0 as u64), a1, splat(v215 as u32));
										v217 = v216;
										v221 = (((a0.wrapping_add(((376u32.wrapping_add(v215) as u64))) as u64)) as *const u8).read_unaligned();
										v223 = (((v221 as u32)) == 1u32);
										v224 = v217;
										v226 = eor_r(v224, splat64(9223372036854775808u64 as u64));
										if v223 {
											v234 = lo::<1, 2>(v226);
											v240 = v234;
											break 'b44;
										} else {
											v238 = eor_r(((lo::<1, 2>(v224))), splat(2147483648u32 as u32));
											v240 = v238;
											break 'b44;
										}
									}
									'b47: {
										if v223 {
											v243 = lo::<1, 2>(shr64(v226, (32u64 as u32) % 64));
											v246 = v243;
											break 'b47;
										} else {
											v246 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v247 = a0.wrapping_add(776u64);
										v250 = v247.wrapping_add(((16u32.wrapping_mul(v215) as u64)));
										v251 = { let a = [(v250 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v253 = clt_r(v240, v251);
										v254 = and_r(v174, v253);
										v255 = any(&v254);
										if v255 {
											{ let b = bits(&v254); let xs = words1(v240); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v250 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v260 = v250.wrapping_add(4u64);
										v261 = { let a = [(v260 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v263 = cgt_r(v240, v261);
										v264 = and_r(v174, v263);
										v265 = any(&v264);
										if v265 {
											{ let b = bits(&v264); let xs = words1(v240); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v260 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v270 = v250.wrapping_add(8u64);
										v271 = { let a = [(v270 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v273 = clt_r(v246, v271);
										v274 = and_r(v174, v273);
										v275 = any(&v274);
										if v275 {
											{ let b = bits(&v274); let xs = words1(v246); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v280 = v250.wrapping_add(12u64);
										v281 = { let a = [(v280 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v283 = cgt_r(v246, v281);
										v284 = and_r(v174, v283);
										v285 = any(&v284);
										if v285 {
											{ let b = bits(&v284); let xs = words1(v246); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v175 {
										v290 = v215.wrapping_add(1u32);
										if v175 {
											if ((v290 < v179)) {
												v215 = v290;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v183 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v185 = a0.wrapping_add(((v183 as u64)));
					v188 = add64(splat64(v185 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v190 = { let a = at(0u64.wrapping_add((v185 as u64)), v96, 4); let xs = words1(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v193 = v190;
					v194 = ceq_r(v193, splat((0i64 as i32) as u32));
					v197 = and_r(v194, cne_r(a2, splat((0i64 as i32) as u32)));
					v198 = bic_r(v18, v197);
					v199 = bsl_r(v198, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v200 = cne_r(v193, splat((0i64 as i32) as u32));
					v204 = and_r(v200, ceq_r(add_r(v193, a2), splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v209 = sub_r(v199, bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v211 = cne_r(v209, splat((0i64 as i32) as u32));
					v212 = and_r(v18, v211);
					v213 = any(&v212);
					if v213 {
						v298 = a0.wrapping_add(644u64);
						{ let a = [(v298 as u64); 8]; let xs = words1(v209); let ys = [0; 8]; let b = bits(&v212); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v304 = mul64(v38, sx64(a2));
				v305 = a0.wrapping_add(636u64);
				v306 = lo::<1, 2>(v304);
				v307 = { let a = [(v305 as u64); 8]; let xs = words1(v306); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v310 = clt_r(add_r(v307, v306), v307);
				v311 = bic_r(v18, v310);
				v312 = bsl_r(v311, splat(0u32 as u32), splat(1u32 as u32));
				v313 = a0.wrapping_add(640u64);
				{ let a = [(v313 as u64); 8]; let xs = words1(add_r((lo::<1, 2>(shr64(v304, (32u64 as u32) % 64))), v312)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if949cb4c1568429f(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<1>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v222: u32;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v223: R<2>;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v229: u32;
	let mut v234: R<2>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v237: R<2>;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v407: u32;
	let mut v408: u32;
	let mut v425: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v433: R<2>;
	let mut v438: R<1>;
	let mut v439: u32;
	let mut v436: R<2>;
	let mut v472: R<1>;
	let mut v473: u32;
	let mut v606: R<2>;
	let mut v607: u64;
	let mut v608: R<1>;
	let mut v609: u32;
	let mut v610: R<1>;
	let mut v611: u32;
	let mut v617: R<2>;
	let mut v618: u64;
	let mut v619: R<1>;
	let mut v620: u32;
	let mut v621: R<1>;
	let mut v622: u32;
	let mut v628: R<2>;
	let mut v629: u64;
	let mut v632: R<2>;
	let mut v633: u64;
	let mut v636: R<2>;
	let mut v637: u64;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v271: bool;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: u32;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: u32;
	let mut v393: R<1>;
	let mut v454: R<1>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v461: u32;
	let mut v463: R<2>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v650: R<2>;
	let mut v651: u64;
	let mut v653: u32;
	let mut v655: R<1>;
	let mut v658: R<1>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: bool;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v592: R<1>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v670: u32;
	let mut v672: bool;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v374: u32;
	let mut v349: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v358: R<2>;
	let mut v362: u32;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v600: u32;
	let mut v601: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v518: R<1>;
	let mut v519: u32;
	let mut v677: R<2>;
	let mut v678: u64;
	let mut v680: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v365: u32;
	let mut v366: u32;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: u32;
	let mut v683: R<2>;
	let mut v685: u32;
	let mut v686: u64;
	let mut v688: R<2>;
	let mut v689: u64;
	let mut v691: u32;
	let mut v692: R<2>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: u64;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v369: u64;
	let mut v370: u32;
	let mut v372: u32;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v541: R<2>;
	let mut v542: R<1>;
	let mut v573: u32;
	let mut v548: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v557: R<2>;
	let mut v561: u32;
	let mut v705: R<2>;
	let mut v709: R<2>;
	let mut v385: u32;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v564: u32;
	let mut v565: u32;
	let mut v714: u64;
	let mut v715: u32;
	let mut v716: bool;
	let mut v568: u64;
	let mut v569: u32;
	let mut v571: u32;
	let mut v724: R<1>;
	let mut v720: u32;
	let mut v722: R<1>;
	let mut v584: u32;
	let mut v726: i32;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v738: R<2>;
	let mut v742: R<2>;
	let mut v734: u32;
	let mut v735: bool;
	let mut v753: R<1>;
	let mut v749: u32;
	let mut v751: R<1>;
	let mut v755: i32;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v764: R<2>;
	let mut v768: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v53 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v93 = (cx.fp as u64 + 102400);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v14, v12, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v14, v12, v96);
			v104 = v10.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v11.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v13.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v41.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words1(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words1(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v90, v104, v107, true);
				v165 = fla(cx.fp as u64 + 105472, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 105472), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = (((cx.fp as u64 + 29396).wrapping_add(first(&v8) as u64 * 216)) as *const u32).read_unaligned();
				v175 = fla(cx.fp as u64 + 45056, 64);
				v177 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v178 = bic_r(v8, v177);
				v179 = any(&v178);
				if v179 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, splat64(v171 as u64), splat(v174 as u32));
					v182 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i52579fc71ee38056(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v171, v174);
					v186 = fla(cx.fp as u64 + 88576, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 88576), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v8, v90, v190);
				v192 = fla(cx.fp as u64 + 85504, 64);
				cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
				v194 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v195 = (((cx.fp as u64 + 85504).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v196 = fla(cx.fp as u64 + 85532, 64);
				v197 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
				v198 = (((cx.fp as u64 + 85532).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v199 = fla(cx.fp as u64 + 85516, 64);
				v200 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v201 = (((cx.fp as u64 + 85516).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v201)) {
					(v204, v205) = (0u32, 0u32);
					'l31: loop {
						'b49: {
							v206 = add_r(splat(v204 as u32), v88);
							v208 = clt_r(v206, splat(v201 as u32));
							v209 = bic_r(v8, v208);
							v211 = add_r(splat(v198 as u32), mul_r(splat(4u32 as u32), v206));
							v213 = add64(splat64(v195 as u64), cat_w(v211, R([vdupq_n_u32(0); 1])));
							v214 = ld_u32(base_on(&v208, 0u64.wrapping_add((v195 as u64))), ix_on(v208, v211), 1);
							v215 = bsl_r(v209, splat(0u32 as u32), v214);
							v216 = fla(cx.fp as u64 + 92160, 8);
							v217 = and_r(v88, splat(7));
							v218 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
							v219 = v89.checked_div(8u32).unwrap_or(0);
							if ((v219 <= 1u32)) {
								v234 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
								(v239, v240) = (v215, 1u32);
								'l37: loop {
									v241 = { let v = words1(v239); let l = words1(splat(v240 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v242 = iota(cx.lid0 % 32);
									v244 = cge_r(v242, splat(v240 as u32));
									v245 = bic_r(v8, v244);
									v246 = bsl_r(v245, v239, v241);
									v248 = cge_r(v217, splat(v240 as u32));
									v250 = bsl_r(v248, add_r(v239, v246), v239);
									v251 = v240.wrapping_shl(1u32 as u32);
									if ((v251 < 8u32)) {
										(v239, v240) = (v250, v251);
										continue 'l37;
									} else {
										v255 = { let v = words1(v250); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v255; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
										v257 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v250, v215), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v260 = fla(cx.fp as u64 + 94980, 8);
										v261 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
										v262 = (((cx.fp as u64 + 95232).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v262 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v264 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b49;
									}
								}
							} else {
								v237 = fla(cx.fp as u64 + 95232, 4);
								(v273, v274) = (v215, 1u32);
								'l38: loop {
									v275 = { let v = words1(v273); let l = words1(splat(v274 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v276 = iota(cx.lid0 % 32);
									v278 = cge_r(v276, splat(v274 as u32));
									v279 = bic_r(v8, v278);
									v280 = bsl_r(v279, v273, v275);
									v282 = cge_r(v217, splat(v274 as u32));
									v284 = bsl_r(v282, add_r(v273, v280), v273);
									v285 = v274.wrapping_shl(1u32 as u32);
									if ((v285 < 8u32)) {
										(v273, v274) = (v284, v285);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<1> = v284; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
											v291 = ceq_r(v217, splat(7u32 as u32));
											v292 = any(&v291);
											if v292 {
												v296 = add64(splat64(v41 as u64), mul64(cat_w(v218, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v297 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(v218); stj_u32(v291, v297, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v219 <= 8u32)) {
												v305 = clt_r(v217, splat(v219 as u32));
												v306 = bic_r(v8, v305);
												v310 = ld_u32(base_on(&v305, 0u64.wrapping_add((v41 as u64))), ix_on(v305, v217), 4);
												v311 = bsl_r(v306, splat(0u32 as u32), v310);
												(v319, v320) = (v311, 1u32);
												'l73: loop {
													v321 = { let v = words1(v319); let l = words1(splat(v320 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v323 = cge_r(v276, splat(v320 as u32));
													v324 = bic_r(v8, v323);
													v325 = bsl_r(v324, v319, v321);
													v327 = cge_r(v217, splat(v320 as u32));
													v329 = bsl_r(v327, add_r(v319, v325), v319);
													v330 = v320.wrapping_shl(1u32 as u32);
													if ((v330 < 8u32)) {
														(v319, v320) = (v329, v330);
														continue 'l73;
													} else {
														v334 = fla(cx.fp as u64 + 94976, 8);
														v335 = sub_r(v329, v311);
														v337 = { let v = words1(v335); let l = words1(and_r(v218, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v338 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v337, v338), v215), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v342 = fla(cx.fp as u64 + 94980, 8);
														v343 = { let v = words1(v329); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v343, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v119 {
														'b94: {
															if v119 {
																if ((0u32 < v219)) {
																	(v365, v366) = (0u32, 0u32);
																	'l102: loop {
																		v369 = v41.wrapping_add((((v365 as u64)).wrapping_mul(4u64)));
																		v370 = (((v369 as u64)) as *const u32).read_unaligned();
																		(((v369 as u64)) as *mut u32).write_unaligned(v366);
																		v372 = v366.wrapping_add(v370);
																		if v119 {
																			v385 = v365.wrapping_add(1u32);
																			if v119 {
																				if ((v385 < v219)) {
																					(v365, v366) = (v385, v372);
																					continue 'l102;
																				} else {
																					v374 = v372;
																					break 'b94;
																				}
																			} else {
																				v374 = v372;
																				break 'b94;
																			}
																		} else {
																			v374 = v372;
																			break 'b94;
																		}
																	}
																} else {
																	v374 = 0u32;
																	break 'b94;
																}
															} else {
																v374 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v374);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v349 = fla(cx.fp as u64 + 94976, 8);
												v353 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v218, 4);
												v354 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v353, v354), v215), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v358 = fla(cx.fp as u64 + 94980, 8);
												v362 = (((v41.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v362 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b91;
											}
										}
										v315 = fla(cx.fp as u64 + 94976, 8);
										v316 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v267 = fla(cx.fp as u64 + 96256, 8);
							v268 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v8, 8);
							v271 = any(&v208);
							if v271 {
								v393 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v211); stj_u32(v208, add_r(splat(v205 as u32), v393), |j| ((0u64.wrapping_add((v195 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v398 = fla(cx.fp as u64 + 92164, 8);
						v399 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v400 = (((cx.fp as u64 + 92164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v401 = v205.wrapping_add(v400);
						v402 = v204.wrapping_add(v89);
						if ((v402 < v201)) {
							(v204, v205) = (v402, v401);
							continue 'l31;
						} else {
							v222 = v401;
							break 'b32;
						}
					}
				} else {
					v222 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v223 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
				v224 = (((cx.fp as u64 + 85504).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v225 = fla(cx.fp as u64 + 85536, 64);
				v226 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
				v227 = (((cx.fp as u64 + 85536).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v228 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
				v229 = (((cx.fp as u64 + 85516).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v229)) {
					(v407, v408) = (0u32, 0u32);
					'l39: loop {
						'b67: {
							v409 = add_r(splat(v407 as u32), v88);
							v411 = clt_r(v409, splat(v229 as u32));
							v412 = bic_r(v8, v411);
							v414 = add_r(splat(v227 as u32), mul_r(splat(4u32 as u32), v409));
							v416 = add64(splat64(v224 as u64), cat_w(v414, R([vdupq_n_u32(0); 1])));
							v417 = ld_u32(base_on(&v411, 0u64.wrapping_add((v224 as u64))), ix_on(v411, v414), 1);
							v418 = bsl_r(v412, splat(0u32 as u32), v417);
							v419 = fla(cx.fp as u64 + 92160, 8);
							v420 = and_r(v88, splat(7));
							v421 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
							v422 = v89.checked_div(8u32).unwrap_or(0);
							if ((v422 <= 1u32)) {
								v433 = fla(cx.fp as u64 + 95232, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
								(v438, v439) = (v418, 1u32);
								'l52: loop {
									v440 = { let v = words1(v438); let l = words1(splat(v439 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v441 = iota(cx.lid0 % 32);
									v443 = cge_r(v441, splat(v439 as u32));
									v444 = bic_r(v8, v443);
									v445 = bsl_r(v444, v438, v440);
									v447 = cge_r(v420, splat(v439 as u32));
									v449 = bsl_r(v447, add_r(v438, v445), v438);
									v450 = v439.wrapping_shl(1u32 as u32);
									if ((v450 < 8u32)) {
										(v438, v439) = (v449, v450);
										continue 'l52;
									} else {
										v454 = { let v = words1(v449); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v454; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
										v456 = fla(cx.fp as u64 + 94976, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v449, v418), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v459 = fla(cx.fp as u64 + 94980, 8);
										v460 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
										v461 = (((cx.fp as u64 + 95232).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v461 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v463 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b67;
									}
								}
							} else {
								v436 = fla(cx.fp as u64 + 95232, 4);
								(v472, v473) = (v418, 1u32);
								'l53: loop {
									v474 = { let v = words1(v472); let l = words1(splat(v473 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v475 = iota(cx.lid0 % 32);
									v477 = cge_r(v475, splat(v473 as u32));
									v478 = bic_r(v8, v477);
									v479 = bsl_r(v478, v472, v474);
									v481 = cge_r(v420, splat(v473 as u32));
									v483 = bsl_r(v481, add_r(v472, v479), v472);
									v484 = v473.wrapping_shl(1u32 as u32);
									if ((v484 < 8u32)) {
										(v472, v473) = (v483, v484);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<1> = v483; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 95232)) as *mut u32).add(8 * r), v.0[r]); } }
											v490 = ceq_r(v420, splat(7u32 as u32));
											v491 = any(&v490);
											if v491 {
												v495 = add64(splat64(v41 as u64), mul64(cat_w(v421, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v496 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(v421); stj_u32(v490, v496, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b112: {
											if ((v422 <= 8u32)) {
												v504 = clt_r(v420, splat(v422 as u32));
												v505 = bic_r(v8, v504);
												v509 = ld_u32(base_on(&v504, 0u64.wrapping_add((v41 as u64))), ix_on(v504, v420), 4);
												v510 = bsl_r(v505, splat(0u32 as u32), v509);
												(v518, v519) = (v510, 1u32);
												'l97: loop {
													v520 = { let v = words1(v518); let l = words1(splat(v519 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v522 = cge_r(v475, splat(v519 as u32));
													v523 = bic_r(v8, v522);
													v524 = bsl_r(v523, v518, v520);
													v526 = cge_r(v420, splat(v519 as u32));
													v528 = bsl_r(v526, add_r(v518, v524), v518);
													v529 = v519.wrapping_shl(1u32 as u32);
													if ((v529 < 8u32)) {
														(v518, v519) = (v528, v529);
														continue 'l97;
													} else {
														v533 = fla(cx.fp as u64 + 94976, 8);
														v534 = sub_r(v528, v510);
														v536 = { let v = words1(v534); let l = words1(and_r(v421, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v537 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v536, v537), v418), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v541 = fla(cx.fp as u64 + 94980, 8);
														v542 = { let v = words1(v528); let l = words1(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v542, |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b112;
													}
												}
											} else {
												'b107: {
													if v119 {
														'b115: {
															if v119 {
																if ((0u32 < v422)) {
																	(v564, v565) = (0u32, 0u32);
																	'l119: loop {
																		v568 = v41.wrapping_add((((v564 as u64)).wrapping_mul(4u64)));
																		v569 = (((v568 as u64)) as *const u32).read_unaligned();
																		(((v568 as u64)) as *mut u32).write_unaligned(v565);
																		v571 = v565.wrapping_add(v569);
																		if v119 {
																			v584 = v564.wrapping_add(1u32);
																			if v119 {
																				if ((v584 < v422)) {
																					(v564, v565) = (v584, v571);
																					continue 'l119;
																				} else {
																					v573 = v571;
																					break 'b115;
																				}
																			} else {
																				v573 = v571;
																				break 'b115;
																			}
																		} else {
																			v573 = v571;
																			break 'b115;
																		}
																	}
																} else {
																	v573 = 0u32;
																	break 'b115;
																}
															} else {
																v573 = 0u32;
																break 'b115;
															}
														}
														(((v41.wrapping_add((((v422 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v573);
														break 'b107;
													} else {
														break 'b107;
													}
												}
												v548 = fla(cx.fp as u64 + 94976, 8);
												v552 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v421, 4);
												v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 95232)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v552, v553), v418), |j| (((cx.fp as u64 + 94976)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v557 = fla(cx.fp as u64 + 94980, 8);
												v561 = (((v41.wrapping_add((((v422 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v561 as u32), |j| (((cx.fp as u64 + 94980)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b112;
											}
										}
										v514 = fla(cx.fp as u64 + 94976, 8);
										v515 = fla(cx.fp as u64 + 96256, 8);
										cpy(at((cx.fp as u64 + 96256), iota(0), 8), at((cx.fp as u64 + 94976), iota(0), 8), &v8, 8);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v466 = fla(cx.fp as u64 + 96256, 8);
							v467 = fla(cx.fp as u64 + 92416, 8);
							cpy(at((cx.fp as u64 + 92416), iota(0), 8), at((cx.fp as u64 + 96256), iota(0), 8), &v8, 8);
							cpy(at((cx.fp as u64 + 92160), iota(0), 8), at((cx.fp as u64 + 92416), iota(0), 8), &v8, 8);
							v470 = any(&v411);
							if v470 {
								v592 = ld_u32(((cx.fp as u64 + 92160)) as *const u8, iota(0), 8);
								{ let i = words1(v414); stj_u32(v411, add_r(splat(v408 as u32), v592), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v597 = fla(cx.fp as u64 + 92164, 8);
						v598 = ld_u32(((cx.fp as u64 + 92164)) as *const u8, iota(0), 8);
						v599 = (((cx.fp as u64 + 92164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v600 = v408.wrapping_add(v599);
						v601 = v407.wrapping_add(v89);
						if ((v601 < v229)) {
							(v407, v408) = (v601, v600);
							continue 'l39;
						} else {
							v425 = v600;
							break 'b40;
						}
					}
				} else {
					v425 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v426 = cne_r(v88, splat(0u32 as u32));
				v427 = v426;
				v428 = bic_r(v8, v427);
				v429 = any(&v428);
				if v429 {
					v606 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v607 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v608 = ld_u32(((cx.fp as u64 + 85532)) as *const u8, iota(0), 64);
					v609 = (((cx.fp as u64 + 85532).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					v610 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v611 = (((cx.fp as u64 + 85516).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					(((v607.wrapping_add(((v609.wrapping_add(4u32.wrapping_mul(v611)) as u64))) as u64)) as *mut u32).write_unaligned(v222);
					v617 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v618 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v619 = ld_u32(((cx.fp as u64 + 85536)) as *const u8, iota(0), 64);
					v620 = (((cx.fp as u64 + 85536).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					v621 = ld_u32(((cx.fp as u64 + 85516)) as *const u8, iota(0), 64);
					v622 = (((cx.fp as u64 + 85516).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					(((v618.wrapping_add(((v620.wrapping_add(4u32.wrapping_mul(v622)) as u64))) as u64)) as *mut u32).write_unaligned(v425);
					v628 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v629 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					(((v629.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v222);
					v632 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v633 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					(((v633.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v425);
					v636 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v637 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v638 = fla(cx.fp as u64 + 85552, 64);
					v639 = ld_u32(((cx.fp as u64 + 85552)) as *const u8, iota(0), 64);
					v640 = (((cx.fp as u64 + 85552).wrapping_add(first(&v428) as u64 * 64)) as *const u32).read_unaligned();
					(((v637.wrapping_add(((v640.wrapping_add(4u32.wrapping_mul(v222)) as u64))) as u64)) as *mut u32).write_unaligned(v425);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v429 {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v428, 64);
					v650 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v651 = (((cx.fp as u64 + 85504).wrapping_add(first(&v428) as u64 * 64)) as *const u64).read_unaligned();
					v653 = (((v651.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v655 = bsl_r(v428, splat(if ((v653 != 0u32)) { u32::MAX } else { 0 }), v426);
					v658 = v655;
					break 'b70;
				} else {
					v658 = v426;
					break 'b70;
				}
			}
			v659 = v658;
			v660 = bic_r(v8, v659);
			v661 = any(&v660);
			if v661 {
				v663 = fla(cx.fp as u64 + 29376, 216);
				v664 = ld_u64(((cx.fp as u64 + 29376)) as *const u8, iota(0), 216);
				v665 = (((cx.fp as u64 + 29376).wrapping_add(first(&v660) as u64 * 216)) as *const u64).read_unaligned();
				v667 = (((v104.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v668 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v90, v667);
				v670 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v672 = i966cff667aeceeac(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v665, v668, v670, v191.wrapping_add(432u64));
				if ((!v672)) {
					cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v660, 64);
					v677 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
					v678 = (((cx.fp as u64 + 85504).wrapping_add(first(&v660) as u64 * 64)) as *const u64).read_unaligned();
					{ let a = [(v678.wrapping_add(8u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v660); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					return;
				} else {
					if v661 {
						'b116: {
							v683 = fla(cx.fp as u64 + 47360, 104);
							v685 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v686 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v90, v685);
							cpy(at((cx.fp as u64 + 85504), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v660, 64);
							v688 = ld_u64(((cx.fp as u64 + 85504)) as *const u8, iota(0), 64);
							v689 = (((cx.fp as u64 + 85504).wrapping_add(first(&v660) as u64 * 64)) as *const u64).read_unaligned();
							v691 = (((v689.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v692 = fla(cx.fp as u64 + 50688, 104);
							v694 = splat(if ((v686 == v686)) { u32::MAX } else { 0 });
							v695 = bic_r(v660, v694);
							v696 = (l64(v162)[first(&v660)] as u64);
							v698 = eq64(v162, splat64(v696 as u64));
							v699 = bic_r(v660, v698);
							v700 = orr_r(v695, v699);
							v701 = any(&v700);
							if v701 {
								i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, splat64(v686 as u64), v162, splat(v691 as u32));
								v705 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v660, 104);
								break 'b116;
							} else {
								ibfbfddc268d6d981(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v686, v696, v691);
								v709 = fla(cx.fp as u64 + 111616, 104);
								cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 111616), iota(0), 104), &v660, 104);
								break 'b116;
							}
						}
						'b126: {
							cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v660, 104);
							i4fdbd6430f91b755(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, v168, v191, v683, 3u32, v115);
							v714 = v115.wrapping_add(360u64);
							v715 = (((v714 as u64)) as *const u32).read_unaligned();
							v716 = (v715 != 0u32);
							if v716 {
								v724 = splat(if v716 { u32::MAX } else { 0 });
								break 'b126;
							} else {
								v720 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v722 = bsl_r(v660, splat(if ((v720 != 0u32)) { u32::MAX } else { 0 }), splat(if v716 { u32::MAX } else { 0 }));
								v724 = v722;
								break 'b126;
							}
						}
						'b135: {
							v726 = (words1(and_r(v724, splat(1)))[first(&v660)] as i32);
							if ((!((v726 != 0)))) {
								'b136: {
									v730 = fla(cx.fp as u64 + 54016, 480);
									v731 = any(&v699);
									if v731 {
										ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, splat64(v191 as u64));
										v738 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
										break 'b136;
									} else {
										ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v696, v191);
										v742 = fla(cx.fp as u64 + 122880, 480);
										cpy(at((cx.fp as u64 + 54016), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
										break 'b136;
									}
								}
								i43b60b1d62b91c5a(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v191, v730, v115);
								break 'b135;
							} else {
								break 'b135;
							}
						}
						'b139: {
							v734 = (((v714 as u64)) as *const u32).read_unaligned();
							v735 = (v734 != 0u32);
							if v735 {
								v753 = splat(if v735 { u32::MAX } else { 0 });
								break 'b139;
							} else {
								v749 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v751 = bsl_r(v660, splat(if ((v749 != 0u32)) { u32::MAX } else { 0 }), splat(if v735 { u32::MAX } else { 0 }));
								v753 = v751;
								break 'b139;
							}
						}
						v755 = (words1(and_r(v753, splat(1)))[first(&v660)] as i32);
						if ((!((v755 != 0)))) {
							'b144: {
								v759 = fla(cx.fp as u64 + 69376, 480);
								v760 = any(&v699);
								if v760 {
									ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, splat64(v191 as u64));
									v764 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
									break 'b144;
								} else {
									ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v696, v191);
									v768 = fla(cx.fp as u64 + 122880, 480);
									cpy(at((cx.fp as u64 + 69376), iota(0), 480), at((cx.fp as u64 + 122880), iota(0), 480), &v660, 480);
									break 'b144;
								}
							}
							i8959eb32feef5362(Cx { fp: cx.fp.wrapping_add(85504), ..cx }, v660, v162, v191, v759, v115);
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		}
	}
}

