//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `cache_reindex`, called.
pub(super) unsafe fn ie3e33fe3cdb475f9(cx: Cx, k: R<2>, a0: u64) {
	let mut v6: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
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
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								i584233b67fc90e6a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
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
}

/// `enc_form`, called.
pub(super) unsafe fn ie425826b66c95d99(cx: Cx, k: R<2>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<2>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `unheld_one`, called.
pub(super) unsafe fn ie4407b2890f3ba3d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: R<4>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v129: R<4>;
	let mut v130: i32;
	let mut v115: R<2>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = i4fabff0d66502a38(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 2]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, a1, a2);
				v30 = fla((cx.fp as u64).wrapping_add(15616), 80);
				i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, v29);
				v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v60, a3, v65, 0u32);
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, a1, a2);
											i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, v115);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v55, a6, a7, v113, v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v125 = mul_r(splat(4u32 as u32), a7);
							v129 = add64(splat64(a6 as u64), add64(splat64(v124 as u64), cat_w(v125, R([vdupq_n_u32(0); 2]))));
							v130 = (v122 as i32);
							{ let i = words2(v125); stj_u32(v55, splat(v130 as u32), |j| ((0u64.wrapping_add((v124 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `names_of`, called.
pub(super) unsafe fn ie45649adc9ef7e20(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v8 = i310ae265fbf6fd4f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		i67dd8783369e0dbf(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i62ab9577cc2f2c54(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = id3689ff59174ee03(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `ix_place`, called.
pub(super) unsafe fn ie4a36b4462bd1f92(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v97: R<2>;
	let mut v81: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v21 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v86 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v76);
											v87 = ice1251a039050e3f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `px_hash_row`, called.
pub(super) unsafe fn ie4abd7d5fdbf41d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v38: R<2>;
	'b4: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v22 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
			(v28, v29) = (0u32, v22);
			'l3: loop {
				'b7: {
					v33 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v28 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v34 = and_r(v1, v33);
					v35 = any(&v34);
					if v35 {
						v40 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, splat(v28 as u32));
						v41 = v40;
						v45 = bsl_r(v34, mul_r(eor_r(v29, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v29);
						v50 = bsl_r(v34, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v29);
						v53 = v50;
						break 'b7;
					} else {
						v53 = v29;
						break 'b7;
					}
				}
				'b12: {
					v54 = any(&v1);
					if v54 {
						v56 = v28.wrapping_add(1u32);
						if v54 {
							if ((v56 < 16u32)) {
								(v28, v29) = (v56, v53);
								continue 'l3;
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
				v38 = eor_r(v53, R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v26 = v38;
				break 'b4;
			}
		} else {
			v24 = i7b613d3607ff501f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn ie4c03fe36ca567cc(cx: Cx) {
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
	i89f73592fef90f12(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_clear_form`, called.
pub(super) unsafe fn ie4d226916d1d958e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words2(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words2(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `ord_a0`, called.
pub(super) unsafe fn ie4fe79b120927e2e(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v42: R<4>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(120u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(132u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `enc_forms`, called.
pub(super) unsafe fn ie513f766a741c6bf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = i6940116a4d157558(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn ie549e051eafc052f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v39: u32;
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
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: R<2>;
	let mut v187: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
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
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v119 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v120 = i67e38734376a172c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(33280);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(28160), 136);
				zrob((cx.fp as u64).wrapping_add(28160), &v104, 136);
				zro(at((cx.fp as u64).wrapping_add(28160), iota(0), 136), &v104, 32);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28160)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(28192), 136);
				zro(at((cx.fp as u64).wrapping_add(28192), iota(0), 136), &v104, 32);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28192)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(28224), 136);
				zro(at((cx.fp as u64).wrapping_add(28224), iota(0), 136), &v104, 64);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(28224)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(28288), 136);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(28288)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(28292), 136);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(28292)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				if v105 {
					(v154, v155) = (0u32, splat(v39 as u32));
					'l13: loop {
						v156 = add64(v135, splat64(32u64 as u64));
						v157 = (v154 as u64);
						v158 = v157.wrapping_mul(4u64);
						v159 = add64(v156, splat64(v158 as u64));
						v163 = bsl_r(v104, splat(400u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32))) as u32), v155);
						v167 = add_r(v163, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(v154 as u32))));
						v170 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v167), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v170, |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(32u64).wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
						v172 = add64(v135, splat64(64u64 as u64));
						v173 = v157.wrapping_mul(8u64);
						v174 = add64(v172, splat64(v173 as u64));
						v179 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v179);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v180 as u64), |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(64u64).wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
						if v105 {
							v187 = v154.wrapping_add(1u32);
							if v105 {
								if ((v187 < 8u32)) {
									(v154, v155) = (v187, v163);
									continue 'l13;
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
			}
			v183 = i98769d382b45413a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe fn ie5657877b7e0ae99(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v107 = cne_r(v75, splat(0u32 as u32));
			v108 = and_r(v94, v107);
			v109 = orr_r(v93, v108);
			v110 = bic_r(v94, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26624);
				if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v61, v64, true);
				v117 = (cx.fp as u64).wrapping_add(75776);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 208);
				v120 = (cx.fp as u64).wrapping_add(33280);
				v121 = v61.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v122);
				v124 = (cx.fp as u64).wrapping_add(20172);
				v125 = (((v124 as u64)) as *const u32).read_unaligned();
				v126 = (cx.fp as u64).wrapping_add(35328);
				id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v123, v125);
				v128 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v131 = (((v121 as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v131);
				v133 = (cx.fp as u64).wrapping_add(37632);
				v135 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v47, v135);
				v137 = (cx.fp as u64).wrapping_add(56320);
				core::ptr::copy((v120 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
				v139 = (((v137 as u64)) as *const u64).read_unaligned();
				v141 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = (cx.fp as u64).wrapping_add(40960);
				i1e8d787f57cf8aae(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v136, v114, v141);
				v144 = (cx.fp as u64).wrapping_add(81920);
				core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 104);
				core::ptr::copy((v142 as u64) as *const u8, (v133 as u64) as *mut u8, 104);
				v147 = (cx.fp as u64).wrapping_add(44288);
				i2b8cb5542aa9563d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v114, v120, v132, v133);
				v149 = (cx.fp as u64).wrapping_add(87552);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 352);
				i2f11b958ef2a5263(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v110, v147, v132, v72);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `semi_change_header`'s chunk of every lane.
pub(super) unsafe fn ie5b2cc8d6a0f78e6(cx: Cx) {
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
	i99af1f73eec32e62(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_passes_inner`, called.
pub(super) unsafe fn ie5f560dc16ff3b20(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64).wrapping_add(7936);
	v47 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v49 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	core::ptr::copy((v47 as u64) as *const u8, (v46 as u64) as *mut u8, 176);
	v52 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(8u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i23d748bd8c5a25bf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v93, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			v116 = ie4fe79b120927e2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = iffc74c45637a5641(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64).wrapping_add(20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words2(v116)[first(&v93) & 7] as u32);
			v122 = (words2(v117)[first(&v93) & 7] as u32);
			v123 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			i5aad28b23251bfdc(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn ie60cdd79c2b5fbc4(cx: Cx) {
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
	ic8f376fff23972d2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn ie60e74edda336dce(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = iea295ae2403c9948(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `house_clear_items_n`, called.
pub(super) unsafe fn ie648a3f02155970e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `consolidate_stats_inner`, called.
pub(super) unsafe fn ie68b7ef0fdf89a89(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(71680);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v121 = fla((cx.fp as u64).wrapping_add(27648), 208);
			if26dda24640e4ec1(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(74240), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(74240), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v126 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v132 = fla((cx.fp as u64).wrapping_add(36352), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(57856), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(57856), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(54784), 64);
			cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(54784)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i1862f181968fd6ff(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v142, v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(80384), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(80384), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			v153 = fla((cx.fp as u64).wrapping_add(45312), 280);
			i86556f192ba29add(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v120, v138);
			v155 = fla((cx.fp as u64).wrapping_add(78848), 280);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(78848), &v6, 280);
			i71edc40c6a948225(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v138, v139, v153, v77, a30, a31, a28);
			return ;
		}
	}
}

/// `merge_segments_inner`, called.
pub(super) unsafe fn ie694b33b00a571f8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			if26dda24640e4ec1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, false);
			v109 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v123);
			i631519fefb9faf6d(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

