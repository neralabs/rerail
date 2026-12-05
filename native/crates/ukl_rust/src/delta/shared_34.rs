//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_clear`, called.
pub(super) unsafe fn i90c0073134bfc289(cx: Cx, k: R<2>, a0: u64) {
	let mut v2: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `sk_group_steps`, called.
pub(super) unsafe fn i91005ab3f95b49de(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<2>, a6: u32, a7: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v54: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v76: R<2>;
	let mut v117: R<2>;
	let mut v86: R<2>;
	let mut v77: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<4>;
	let mut v96: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v145: u32;
	let mut v112: R<4>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v21), 4);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((cx.fp as u64).wrapping_add(3072), 8);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((cx.fp as u64).wrapping_add(3328), 8);
					id622937653b1a086(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v36, a5, a6, a7);
					v39 = fla((cx.fp as u64).wrapping_add(8704), 8);
					cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(8704), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(3328), &v3, 8);
					v42 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 8);
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((cx.fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 2]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((cx.fp as u64).wrapping_add(4096), 8);
					ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, v63, a5, a6, a7);
					v66 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((cx.fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2])));
						v129 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 2])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((cx.fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((cx.fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((cx.fp as u64).wrapping_add(3076), 8);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = ld_u32(((cx.fp as u64).wrapping_add(3076)) as *const u8, iota(0), 8);
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `span_set`, called.
pub(super) unsafe fn i9138ecd1836eb6b6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `ch_arity`, called.
pub(super) unsafe fn i91acf36affc5a4a9(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(38144), 352);
			v20 = fla((cx.fp as u64).wrapping_add(49408), 352);
			i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v1, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(89600), 352);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(89600), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(49408), &v1, 352);
			v25 = fla((cx.fp as u64).wrapping_add(38444), 352);
			{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(38444)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(38424), 352);
			{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(38424)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(38408), 352);
			{ let i = words2(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(38408)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(38416), 352);
			{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(38416)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(38144), &v1, 352);
			v35 = fla((cx.fp as u64).wrapping_add(19200), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v1, 352);
			v38 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v49, a0, v14, v43);
							v54 = fla((cx.fp as u64).wrapping_add(37632), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v49, a0, v53);
							v56 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v49, 80);
							v58 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v49, v54, v43, splat(2u32 as u32));
							v59 = eq64(v58, a3);
							v60 = v59;
							v61 = and_r(v49, v60);
							v62 = any(&v61);
							if v62 {
								v65 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v61, a0, v14, v43);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v61, a0, v65);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v61, 80);
								v68 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v61, v54, v43, splat(3u32 as u32));
								v70 = bsl_r(v61, eq64(v68, a4), v59);
								v73 = v70;
								break 'b11;
							} else {
								v73 = v59;
								break 'b11;
							}
						}
						v74 = v73;
						v75 = and_r(v49, v74);
						v77 = bsl_r(v75, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v79 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v49, v18);
							(v42, v43, v44) = (v49, v79, v77);
							continue 'l4;
						} else {
							v40 = v77;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i91d0881b6bd0657c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn i92240420455c8599(cx: Cx, k: R<2>, a0: u64, a1: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, splat64(a1 as u64));
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `wv_doc`, called.
pub(super) unsafe fn i92327abeb9b1f155(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v22 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v36 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v56 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i37e543553c048249(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `k0_args`, called.
pub(super) unsafe fn i9257bd2ead3ca0e2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: i64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i45c6074e50f72dfb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i8711d3f6da96f9d4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i319879e051bea9e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = id85c26a460e84ade(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = (((v17 as u64)) as *const u64).read_unaligned();
						v75 = (((v17 as u64)) as *const u64).read_unaligned();
						v76 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = (((v17 as u64)) as *const u64).read_unaligned();
						v78 = (((v17 as u64)) as *const u64).read_unaligned();
						v79 = iba399a7bebc7f15b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ukl_tg_min`, called.
pub(super) unsafe fn i925fe1090cb6b36e(cx: Cx, k: R<2>, a0: u32, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v38: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v39: u32;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words2(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words2(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let i = words2(v11); stj_u32(v20, splat(v17 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v51 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v44, v34), 4);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = ld_u32(base_on(&v54, 0u64.wrapping_add((a3 as u64))), ix_on(v54, v34), 4);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words2(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `enc_slope`, called.
pub(super) unsafe fn i927f83e6f20a7148(cx: Cx, k: R<2>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<2>;
	let mut v55: i64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v59: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u64;
	let mut v70: i64;
	let mut v71: bool;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: i64;
	let mut v84: u64;
	let mut v85: i64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v109: u64;
	let mut v113: u64;
	let mut v115: i64;
	let mut v120: i64;
	let mut v117: u64;
	let mut v118: i64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: i64;
	let mut v150: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v55 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v17 = (cx.fp as u64).wrapping_add(768);
				v18 = (cx.fp as u64).wrapping_add(7424);
				(((v18 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v21 = (cx.fp as u64).wrapping_add(7432);
				(((v21 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v24 = (cx.fp as u64).wrapping_add(8192);
				core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 16);
				v26 = (cx.fp as u64).wrapping_add(1792);
				core::ptr::copy((v24 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				(((v18 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v21 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 16);
				v33 = (cx.fp as u64).wrapping_add(2304);
				core::ptr::copy((v24 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
				v35 = (cx.fp as u64).wrapping_add(7168);
				core::ptr::copy((v26 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
				v37 = (cx.fp as u64).wrapping_add(7680);
				core::ptr::copy((v33 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				v39 = (((v35 as u64)) as *const u64).read_unaligned();
				v40 = (((v37 as u64)) as *const u64).read_unaligned();
				(((v24 as u64)) as *mut u64).write_unaligned(v39.wrapping_sub(v40));
				v43 = (cx.fp as u64).wrapping_add(8200);
				v44 = (cx.fp as u64).wrapping_add(7176);
				v45 = (((v44 as u64)) as *const i64).read_unaligned();
				v46 = (v45 as u64);
				v47 = (cx.fp as u64).wrapping_add(7688);
				v48 = (((v47 as u64)) as *const i64).read_unaligned();
				v50 = v46.wrapping_sub(((v48 as u64)));
				v51 = (((v35 as u64)) as *const u64).read_unaligned();
				v52 = (((v37 as u64)) as *const u64).read_unaligned();
				if ((v51 < v52)) {
					v59 = 1u32;
					break 'b6;
				} else {
					v59 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				(((v43 as u64)) as *mut i64).write_unaligned(((v50.wrapping_sub(((v59 as u64))) as i64)));
				v64 = (cx.fp as u64).wrapping_add(8704);
				core::ptr::copy((v24 as u64) as *const u8, (v64 as u64) as *mut u8, 16);
				v66 = (cx.fp as u64).wrapping_add(1280);
				core::ptr::copy((v64 as u64) as *const u8, (v66 as u64) as *mut u8, 16);
				core::ptr::copy((v66 as u64) as *const u8, (v17 as u64) as *mut u8, 16);
				v69 = (cx.fp as u64).wrapping_add(776);
				v70 = (((v69 as u64)) as *const i64).read_unaligned();
				v71 = (v70 < (0i64 as i64));
				(((v18 as u64)) as *mut u64).write_unaligned(0u64);
				(((v21 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 16);
				v75 = (cx.fp as u64).wrapping_add(4096);
				core::ptr::copy((v24 as u64) as *const u8, (v75 as u64) as *mut u8, 16);
				core::ptr::copy((v75 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
				core::ptr::copy((v17 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				v79 = (((v35 as u64)) as *const u64).read_unaligned();
				v80 = (((v37 as u64)) as *const u64).read_unaligned();
				(((v24 as u64)) as *mut u64).write_unaligned(v79.wrapping_sub(v80));
				v83 = (((v44 as u64)) as *const i64).read_unaligned();
				v84 = (v83 as u64);
				v85 = (((v47 as u64)) as *const i64).read_unaligned();
				v87 = v84.wrapping_sub(((v85 as u64)));
				v88 = (((v35 as u64)) as *const u64).read_unaligned();
				v89 = (((v37 as u64)) as *const u64).read_unaligned();
				if ((v88 < v89)) {
					v94 = 1u32;
					break 'b9;
				} else {
					v94 = 0u32;
					break 'b9;
				}
			}
			'b12: {
				(((v43 as u64)) as *mut i64).write_unaligned(((v87.wrapping_sub(((v94 as u64))) as i64)));
				core::ptr::copy((v24 as u64) as *const u8, (v64 as u64) as *mut u8, 16);
				v100 = (cx.fp as u64).wrapping_add(3584);
				core::ptr::copy((v64 as u64) as *const u8, (v100 as u64) as *mut u8, 16);
				core::ptr::copy((v100 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
				v103 = (cx.fp as u64).wrapping_add(7936);
				core::ptr::copy((v17 as u64) as *const u8, (v103 as u64) as *mut u8, 16);
				v105 = (cx.fp as u64).wrapping_add(8448);
				if v71 {
					v107 = (((v18 as u64)) as *const u64).read_unaligned();
					v111 = v107;
					break 'b12;
				} else {
					v109 = (((v103 as u64)) as *const u64).read_unaligned();
					v111 = v109;
					break 'b12;
				}
			}
			'b15: {
				(((v105 as u64)) as *mut u64).write_unaligned(v111);
				v113 = (cx.fp as u64).wrapping_add(8456);
				if v71 {
					v115 = (((v21 as u64)) as *const i64).read_unaligned();
					v120 = v115;
					break 'b15;
				} else {
					v117 = (cx.fp as u64).wrapping_add(7944);
					v118 = (((v117 as u64)) as *const i64).read_unaligned();
					v120 = v118;
					break 'b15;
				}
			}
			(((v113 as u64)) as *mut i64).write_unaligned(v120);
			v122 = (cx.fp as u64).wrapping_add(9216);
			core::ptr::copy((v105 as u64) as *const u8, (v122 as u64) as *mut u8, 16);
			v124 = (cx.fp as u64).wrapping_add(3072);
			core::ptr::copy((v122 as u64) as *const u8, (v124 as u64) as *mut u8, 16);
			core::ptr::copy((v124 as u64) as *const u8, (v17 as u64) as *mut u8, 16);
			v128 = (a2.wrapping_sub(1u32) as u64);
			v129 = (((v17 as u64)) as *const u64).read_unaligned();
			v130 = v129.wrapping_shl(16u64 as u32);
			v131 = (((v17 as u64)) as *const u64).read_unaligned();
			v134 = v131.wrapping_shr(48u64 as u32).checked_rem(v128).unwrap_or(0).wrapping_shl(32u64 as u32);
			v136 = (v134 | v130.wrapping_shr(32u64 as u32));
			v137 = v136.checked_div(v128).unwrap_or(0);
			v139 = v136.checked_rem(v128).unwrap_or(0).wrapping_shl(32u64 as u32);
			v142 = (v139 | ((v130 & ((4294967295u32 as u64)))));
			v143 = v137.wrapping_shl(32u64 as u32);
			v145 = (v143 | v142.checked_div(v128).unwrap_or(0));
			if v71 {
				v148 = (0u64.wrapping_sub(v145) as i64);
				v55 = v148;
				break 'b3;
			} else {
				v150 = (v145 as i64);
				v55 = v150;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `replace_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i9280f67b232634ce(cx: Cx) {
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
	i0dd91b156a77710c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_xpasses_again_inner`, called.
pub(super) unsafe fn i9284b06897c99705(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = if643acef0eb67040(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i1d8c65d6519d6050(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		if v60 {
			i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn i92b0b355ccc3ab6f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i3c31f9e0ff724fbb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i7146784786cd6205(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i6c5076f26b18b29a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i9fe6d42ba7f2c591(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `ord_a1`, called.
pub(super) unsafe fn i92cc8ef92897b8f9(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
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
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 2])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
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

/// `k0_pass_clear_items`'s chunk of every lane.
pub(super) unsafe fn i92fbaa4f9ef01902(cx: Cx) {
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
	i0e4c1a77909e9ba1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_key_hash`, called.
pub(super) unsafe fn i92fd2f3da8ca9a58(cx: Cx, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `atoms_end`, called.
pub(super) unsafe fn i9300ae6803aad0d9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `ix_entry`, called.
pub(super) unsafe fn i932507cafdad7839(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `change_rows_header`'s chunk of every lane.
pub(super) unsafe fn i934959b17e7a512c(cx: Cx) {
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
	ic3c0bbb74cfc4bae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn i939d96934e154b6e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v32: R<2>;
	let mut v41: bool;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v165: bool;
	let mut v114: bool;
	let mut v127: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v125: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v195: R<2>;
	let mut v302: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v236: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<2>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v272: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v282: bool;
	let mut v299: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	'b4: {
		v4 = k;
		v25 = ceq_r(a5, splat(4294967295u32 as u32));
		v26 = and_r(v4, v25);
		v27 = bic_r(v4, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39, v40) = (v27, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v34);
					if v41 {
						v49 = add64(a0, splat64(176u64 as u64));
						v50 = lda_u64(v49, v34);
						v54 = lda_u32(add64(v50, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
						v55 = clt_r(splat(v35 as u32), v54);
						v58 = and_r(v55, clt_r(v36, splat(2u32 as u32)));
						v59 = and_r(v34, v58);
						v60 = any(&v59);
						if v60 {
							'b14: {
								v63 = add64(a0, splat64(184u64 as u64));
								v64 = lda_u64(v63, v59);
								v65 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v59, v64, a2, splat(v35 as u32));
								v66 = ceq_r(v65, splat(4294967295u32 as u32));
								v67 = v66;
								v68 = bic_r(v59, v67);
								v69 = any(&v68);
								if v69 {
									v72 = lda_u64(v49, v68);
									v79 = lda_u32(add64(v72, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v35))) as u32)), R([vdupq_n_u32(0); 2]))), v68);
									v81 = bsl_r(v68, cne_r(v79, splat(1u32 as u32)), v66);
									v84 = v81;
									break 'b14;
								} else {
									v84 = v66;
									break 'b14;
								}
							}
							'b22: {
								v85 = v84;
								v86 = and_r(v59, v85);
								v87 = bic_r(v59, v86);
								v88 = bic_r(v87, v26);
								v89 = any(&v88);
								if v89 {
									'b24: {
										v92 = ceq_r(v36, splat(0u32 as u32));
										v93 = and_r(v88, v92);
										v94 = bic_r(v88, v92);
										v95 = any(&v93);
										if v95 {
											v106 = bsl_r(v93, v65, v37);
											v107 = lda_u64(v63, v93);
											v108 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v93, a0, v107, a2, a3, a4, splat(v35 as u32));
											v109 = bsl_w(v93, v108, v38);
											(v112, v113) = (v106, v109);
											break 'b24;
										} else {
											(v112, v113) = (v37, v38);
											break 'b24;
										}
									}
									'b34: {
										v114 = any(&v94);
										if v114 {
											v116 = bsl_r(v94, v65, v39);
											v117 = lda_u64(v63, v94);
											v118 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, a0, v117, a2, a3, a4, splat(v35 as u32));
											v119 = bsl_w(v94, v118, v40);
											(v122, v123) = (v116, v119);
											break 'b34;
										} else {
											(v122, v123) = (v39, v40);
											break 'b34;
										}
									}
									v125 = bsl_r(v88, add_r(v36, splat(1u32 as u32)), v36);
									(v98, v99, v100, v101, v102) = (v125, v112, v113, v122, v123);
									break 'b22;
								} else {
									(v98, v99, v100, v101, v102) = (v36, v37, v38, v39, v40);
									break 'b22;
								}
							}
							v103 = bic_r(v59, v26);
							v104 = any(&v103);
							if v104 {
								v127 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37, v38, v39, v40) = (v103, v127, v98, v99, v100, v101, v102);
								continue 'l3;
							} else {
								(v43, v44, v45, v46, v47) = (v98, v99, v101, v100, v102);
								break 'b9;
							}
						} else {
							(v43, v44, v45, v46, v47) = (v36, v37, v39, v38, v40);
							break 'b9;
						}
					} else {
						(v43, v44, v45, v46, v47) = (v36, v37, v39, v38, v40);
						break 'b9;
					}
				}
				if v28 {
					'b19: {
						v130 = fla((cx.fp as u64).wrapping_add(10752), 352);
						v131 = fla((cx.fp as u64).wrapping_add(22016), 352);
						v132 = (l64(a0)[first(&v27) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v27, v134);
						v136 = any(&v135);
						if v136 {
							i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v27, a0, a5);
							v140 = fla((cx.fp as u64).wrapping_add(52736), 352);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v27, 352);
							break 'b19;
						} else {
							i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v27, v132, a5);
							v144 = fla((cx.fp as u64).wrapping_add(52736), 352);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v27, 352);
							break 'b19;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v27, 352);
					v148 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words2(iota(0)); stj_u32(v27, v43, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v150 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v151 = cat_w(v44, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v27, orr_r(v151, shl64(cat_w(v45, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v156 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words2(iota(0)); stj_u64(v27, v46, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v158 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words2(iota(0)); stj_u64(v27, v47, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v160 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v27, v130);
					(v162, v163, v164) = (v27, v160, splat(4294967295u32 as u32));
					'l23: loop {
						'b33: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b38: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v26);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l37: loop {
												'b45: {
													v193 = any(&v190);
													if v193 {
														v200 = add64(a0, splat64(176u64 as u64));
														v201 = lda_u64(v200, v190);
														v205 = lda_u32(add64(v201, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v190);
														v208 = and_r(clt_r(splat(v191 as u32), v205), v192);
														v209 = and_r(v190, v208);
														v210 = any(&v209);
														if v210 {
															'b48: {
																v216 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191))) as u32));
																v217 = lda_u64(v200, v209);
																v220 = lda_u32(add64(v217, cat_w(v216, R([vdupq_n_u32(0); 2]))), v209);
																v222 = ceq_r(v220, splat(3u32 as u32));
																v223 = and_r(v209, v222);
																v224 = bic_r(v209, v222);
																v225 = any(&v223);
																if v225 {
																	v228 = add64(a0, splat64(184u64 as u64));
																	v229 = lda_u64(v228, v223);
																	v230 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, v229, a2, a5, v163, splat(v191 as u32));
																	v231 = lda_u64(v228, v223);
																	v232 = lda_u64(v200, v223);
																	v236 = lda_u32(add64(v232, cat_w(add_r(v216, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v223);
																	v239 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, v231, a2, a5, v163, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v241 = bsl_r(v223, eq64(v230, v239), v192);
																	v244 = v241;
																	break 'b48;
																} else {
																	v244 = v192;
																	break 'b48;
																}
															}
															'b53: {
																v245 = any(&v224);
																if v245 {
																	'b54: {
																		v247 = ceq_r(v220, splat(4u32 as u32));
																		v250 = orr_r(v247, ceq_r(v220, splat(5u32 as u32)));
																		v251 = and_r(v224, v250);
																		v252 = bic_r(v224, v250);
																		v253 = any(&v251);
																		if v253 {
																			v261 = lda_u64(add64(a0, splat64(184u64 as u64)), v251);
																			v262 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, a0, v261, a2, a5, v163, splat(v191 as u32));
																			v263 = lda_u64(v200, v251);
																			v267 = lda_u32(add64(v263, cat_w(add_r(v216, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v251);
																			v268 = cat_w(v267, R([vdupq_n_u32(0); 2]));
																			v272 = lda_u32(add64(v263, cat_w(add_r(v216, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v251);
																			v278 = bsl_r(v251, eq64(v262, orr_r(v268, shl64(cat_w(v272, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v244);
																			v281 = v278;
																			break 'b54;
																		} else {
																			v281 = v244;
																			break 'b54;
																		}
																	}
																	v282 = any(&v252);
																	if v282 {
																		v285 = ceq_r(v220, splat(1u32 as u32));
																		v286 = and_r(v252, v285);
																		v287 = any(&v286);
																		if v287 {
																			v290 = add64(a0, splat64(184u64 as u64));
																			v291 = lda_u64(v290, v286);
																			v292 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v286, a0, v291, a2, a5, v163, splat(v191 as u32));
																			v293 = lda_u64(v290, v286);
																			v294 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v286, a0, v293, a2, a3, a4, splat(v191 as u32));
																			v296 = bsl_r(v286, eq64(v292, v294), v281);
																			v256 = v296;
																			break 'b53;
																		} else {
																			v256 = v281;
																			break 'b53;
																		}
																	} else {
																		v256 = v281;
																		break 'b53;
																	}
																} else {
																	v256 = v244;
																	break 'b53;
																}
															}
															v257 = bic_r(v209, v26);
															v258 = any(&v257);
															if v258 {
																v299 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v257, v299, v256);
																continue 'l37;
															} else {
																v195 = v256;
																break 'b45;
															}
														} else {
															v195 = v192;
															break 'b45;
														}
													} else {
														v195 = v192;
														break 'b45;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b38;
											}
										} else {
											v186 = v164;
											break 'b38;
										}
									}
									v187 = bic_r(v172, v26);
									v188 = any(&v187);
									if v188 {
										v302 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v187, v130);
										(v162, v163, v164) = (v187, v302, v186);
										continue 'l23;
									} else {
										v167 = v186;
										break 'b33;
									}
								} else {
									v167 = v164;
									break 'b33;
								}
							} else {
								v167 = v164;
								break 'b33;
							}
						}
						v168 = bsl_r(v27, v167, splat(4294967295u32 as u32));
						v32 = v168;
						break 'b4;
					}
				} else {
					v32 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v32 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

