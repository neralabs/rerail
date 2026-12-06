//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bad80d6ea230943(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v94: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v113: R<1>;
	let mut v119: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v121: R<1>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words1(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
											continue 'l20;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				'b27: {
					i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words1(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v121 = add_r(a3, splat(216u32 as u32));
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bd1f7369b298f27(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bdc69e9fcdce083(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		iee03e93c085ee3bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c2e69a4efd0921b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: i32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v23: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v50: u32;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v81: R<1>;
	let mut v115: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v105: u32;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0i32;
	(v18, v19, v20) = (v4, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v37 = lda_u32(add64(a1, splat64(56u64 as u64)), v18);
				v39 = clt_r(splat(v19 as u32), v37);
				v40 = and_r(v18, v39);
				v41 = any(&v40);
				if v41 {
					v44 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v40, a1, a2, splat(v19 as u32));
					v46 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v40, 0u64, 0u32, v20, v44);
					v47 = bsl_w(v40, v46, v20);
					if v41 {
						v50 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v40, v50, v47);
						continue 'l1;
					} else {
						v23 = v47;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		v24 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, 24301u64);
		v25 = lda_u64(a0, v4);
		v27 = lda_u64(add64(v25, splat64(616u64 as u64)), v4);
		v29 = add64(v25, v27);
		v30 = lda_u64(a0, v4);
		v32 = lda_u32(add64(v30, splat64(632u64 as u64)), v4);
		v34 = and_r((lo::<1, 2>(v24)), v32);
		(v53, v54, v55, v56) = (v4, v34, splat(v16 as u32), v10);
		'l9: loop {
			'b13: {
				v60 = { let a = l64(add64(v29, mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v53); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v62 = ceq_r(v60, splat(0u32 as u32));
				v63 = and_r(v53, v62);
				v64 = bsl_r(v63, splat((0i64 as i32) as u32), v55);
				v65 = orr_r(v56, v63);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					(v76, v77, v78) = (v66, 0u32, splat(if true { u32::MAX } else { 0 }));
					'l12: loop {
						'b20: {
							v79 = any(&v76);
							if v79 {
								v87 = lda_u32(add64(a1, splat64(56u64 as u64)), v76);
								v90 = and_r(clt_r(splat(v77 as u32), v87), v78);
								v91 = and_r(v76, v90);
								v92 = any(&v91);
								if v92 {
									v95 = lda_u64(a0, v91);
									v97 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v91, v95, sub_r(v60, splat(1u32 as u32)), splat(v77 as u32));
									v98 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v91, a1, a2, splat(v77 as u32));
									v100 = bsl_r(v91, eq64(v97, v98), v78);
									v101 = bic_r(v91, v65);
									v102 = any(&v101);
									if v102 {
										v105 = v77.wrapping_add(1u32);
										(v76, v77, v78) = (v101, v105, v100);
										continue 'l12;
									} else {
										v81 = v100;
										break 'b20;
									}
								} else {
									v81 = v78;
									break 'b20;
								}
							} else {
								v81 = v78;
								break 'b20;
							}
						}
						v82 = v81;
						v83 = and_r(v66, v82);
						v84 = any(&v83);
						if v84 {
							v108 = lda_u64(a0, v83);
							v109 = ib32c04f33a7d028a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v108, v54);
							v110 = bsl_r(v83, v109, v64);
							v111 = orr_r(v65, v83);
							(v71, v72) = (v111, v110);
							break 'b13;
						} else {
							(v71, v72) = (v65, v64);
							break 'b13;
						}
					}
				} else {
					(v71, v72) = (v65, v64);
					break 'b13;
				}
			}
			v73 = bic_r(v53, v71);
			v74 = any(&v73);
			if v74 {
				v115 = and_r(add_r(v54, splat(1u32 as u32)), v32);
				if v74 {
					(v53, v54, v55, v56) = (v73, v115, v72, v71);
					continue 'l9;
				} else {
					return v72;
				}
			} else {
				return v72;
			}
		}
	}
}

/// `wave_map_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c4c4a60a66481f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c6dc54d3fa725eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v232: R<2>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v261: R<1>;
	let mut v300: R<1>;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v305: bool;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v443: R<1>;
	let mut v444: u32;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v334: u32;
	let mut v338: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v353: R<2>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v388: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v1343: R<1>;
	let mut v1344: bool;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v1394: R<1>;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v1400: R<1>;
	let mut v1401: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	let mut v1402: R<1>;
	let mut v1403: bool;
	let mut v505: R<1>;
	let mut v503: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v1448: R<1>;
	let mut v1449: u32;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v1453: bool;
	let mut v512: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<1>;
	let mut v743: R<2>;
	let mut v745: R<1>;
	let mut v746: R<2>;
	let mut v747: R<1>;
	let mut v748: R<2>;
	let mut v749: R<1>;
	let mut v750: R<2>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v1462: R<1>;
	let mut v1463: R<1>;
	let mut v1464: bool;
	let mut v1455: R<1>;
	let mut v1456: R<1>;
	let mut v1457: R<1>;
	let mut v518: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v514: R<1>;
	let mut v757: R<2>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v1468: R<1>;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1473: R<1>;
	let mut v1474: R<1>;
	let mut v1475: bool;
	let mut v1458: R<1>;
	let mut v1459: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v595: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<1>;
	let mut v1481: R<1>;
	let mut v1483: R<1>;
	let mut v1485: R<1>;
	let mut v1486: R<1>;
	let mut v1487: R<1>;
	let mut v1488: bool;
	let mut v1491: R<1>;
	let mut v1492: R<1>;
	let mut v1493: R<1>;
	let mut v1576: R<1>;
	let mut v1578: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v596: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v1497: R<2>;
	let mut v1498: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1504: R<1>;
	let mut v1505: R<1>;
	let mut v1511: R<1>;
	let mut v1512: R<1>;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1494: R<1>;
	let mut v1495: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v548: bool;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v598: R<1>;
	let mut v790: R<1>;
	let mut v793: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v1520: R<1>;
	let mut v1521: R<1>;
	let mut v1522: R<1>;
	let mut v1523: R<1>;
	let mut v1524: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1529: R<1>;
	let mut v1530: R<1>;
	let mut v1531: bool;
	let mut v1567: u32;
	let mut v557: R<1>;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v808: R<1>;
	let mut v809: u32;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v1340: u32;
	let mut v1535: R<1>;
	let mut v1551: R<2>;
	let mut v1552: R<2>;
	let mut v1559: R<2>;
	let mut v1560: R<2>;
	let mut v567: R<1>;
	let mut v576: R<1>;
	let mut v569: R<2>;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v558: R<1>;
	let mut v559: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v815: bool;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v831: R<2>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v590: u32;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: u32;
	let mut v665: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v666: bool;
	let mut v853: R<2>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v880: R<1>;
	let mut v668: bool;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v868: u32;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v891: R<1>;
	let mut v892: u32;
	let mut v893: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v894: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v915: bool;
	let mut v896: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v970: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v706: R<2>;
	let mut v919: R<1>;
	let mut v922: R<1>;
	let mut v897: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: bool;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v707: R<2>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v716: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1003: R<1>;
	let mut v1033: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: bool;
	let mut v730: R<2>;
	let mut v732: u32;
	let mut v931: R<2>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: bool;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1023: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1015: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v940: R<1>;
	let mut v943: R<1>;
	let mut v946: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1024: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1111: R<1>;
	let mut v1114: R<1>;
	let mut v1058: R<2>;
	let mut v1071: R<2>;
	let mut v1073: R<1>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1089: R<2>;
	let mut v1199: R<1>;
	let mut v1200: u32;
	let mut v1201: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v1031: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v1202: bool;
	let mut v953: u32;
	let mut v1120: R<2>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: bool;
	let mut v1128: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: bool;
	let mut v1204: R<1>;
	let mut v1135: R<2>;
	let mut v1136: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: bool;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v1226: R<2>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<1>;
	let mut v1234: R<2>;
	let mut v1237: R<1>;
	let mut v1238: R<1>;
	let mut v1239: bool;
	let mut v1214: R<1>;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1218: R<1>;
	let mut v1148: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1181: R<1>;
	let mut v1184: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1250: R<1>;
	let mut v1255: R<2>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: bool;
	let mut v1261: R<1>;
	let mut v1262: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1172: R<1>;
	let mut v1175: R<1>;
	let mut v1189: R<1>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: R<1>;
	let mut v1306: R<1>;
	let mut v1307: bool;
	let mut v1263: R<1>;
	let mut v1265: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1272: R<1>;
	let mut v1284: R<2>;
	let mut v1285: R<2>;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1298: R<1>;
	let mut v1299: bool;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1311: R<1>;
	let mut v1314: R<1>;
	let mut v1315: R<1>;
	let mut v1316: R<1>;
	let mut v1317: bool;
	let mut v1337: u32;
	let mut v1320: R<1>;
	let mut v1323: R<1>;
	let mut v1324: bool;
	let mut v1327: R<1>;
	let mut v1328: R<1>;
	let mut v1331: R<1>;
	let mut v1334: R<1>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 7] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 7] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 7] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = if50f4d87dc59b2ac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = i629362bb9a8ae21c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 1]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 1]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 1]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v167 = lda_u32(v162, v157);
								v168 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v173 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = ibf0aac7b214b037d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words1(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 1]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i8c2566797b2ad84f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v130, v79, (lo::<1, 2>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v135, v79, (lo::<1, 2>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
						v141 = lo::<1, 2>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words1(v198)[first(&v151) & 7] as u32);
								v200 = icb3c9e06de8c1b7d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<1, 2>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v79, splat(0u32 as u32));
						{ let i = words1(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = i48572d7a11f34cb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 1]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = icb3a209fa0db47a7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 1])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<1, 2>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<1, 2>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words1(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510, v511) = (v476, 0u32, v477, splat(4294967295u32 as u32));
												'l70: loop {
													'b83: {
														v512 = any(&v508);
														if v512 {
															v518 = clt_r(splat(v509 as u32), v120);
															v522 = and_r(and_r(v518, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v523 = and_r(v508, v522);
															v524 = any(&v523);
															if v524 {
																'b99: {
																	v527 = cne_r(a7, splat(4294967295u32 as u32));
																	v528 = v527;
																	v529 = and_r(v523, v528);
																	v530 = bic_r(v523, v528);
																	v531 = any(&v529);
																	if v531 {
																		v536 = and_r(v527, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																		v537 = and_r(v529, v536);
																		v538 = bic_r(v529, v536);
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 1]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = ieca1e592c0e9e8db(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
																			v551 = bsl_r(v538, v550, v543);
																			v547 = v551;
																			break 'b99;
																		} else {
																			v547 = v543;
																			break 'b99;
																		}
																	} else {
																		v547 = splat(v37 as u32);
																		break 'b99;
																	}
																}
																'b120: {
																	v548 = any(&v530);
																	if v548 {
																		'b126: {
																			if ((v509 == 0u32)) {
																				v567 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = icc6933eb2c64ddef(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
																				v576 = v574;
																				break 'b126;
																			}
																		}
																		v577 = bsl_r(v530, v576, v547);
																		v557 = v577;
																		break 'b120;
																	} else {
																		v557 = v547;
																		break 'b120;
																	}
																}
																'b133: {
																	v558 = bsl_r(v523, v557, v511);
																	v559 = (v509 as u64);
																	v562 = eq64(and_r(shr64(v445, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v563 = v562;
																	v564 = and_r(v523, v563);
																	v565 = any(&v564);
																	if v565 {
																		v579 = i078fa9580ef17834(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
																		v580 = bsl_r(v564, v579, v562);
																		v583 = v580;
																		break 'b133;
																	} else {
																		v583 = v562;
																		break 'b133;
																	}
																}
																v584 = v583;
																v585 = and_r(v523, v584);
																v586 = bsl_r(v585, splat(v509 as u32), v510);
																v587 = bic_r(v523, v447);
																v588 = any(&v587);
																if v588 {
																	v590 = v509.wrapping_add(1u32);
																	(v508, v509, v510, v511) = (v587, v590, v586, v558);
																	continue 'l70;
																} else {
																	v514 = v586;
																	break 'b83;
																}
															} else {
																v514 = v510;
																break 'b83;
															}
														} else {
															v514 = v510;
															break 'b83;
														}
													}
													v515 = bic_r(v476, v447);
													v516 = cne_r(v514, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v515, 0u32, v514);
													'l91: loop {
														'b112: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v120);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v445, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v447);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l91;
																	} else {
																		v598 = v621;
																		break 'b112;
																	}
																} else {
																	v598 = v595;
																	break 'b112;
																}
															} else {
																v598 = v595;
																break 'b112;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 1])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = add64(a0, splat64(180u64 as u64));
																v630 = lda_u32(v629, v604);
																v631 = cne_r(a7, splat(4294967295u32 as u32));
																v634 = and_r(v631, clt_r(v598, splat(64u32 as u32)));
																v635 = and_r(v604, v634);
																v636 = bic_r(v604, v634);
																v641 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 1]))), v635);
																v642 = any(&v636);
																if v642 {
																	v645 = ieca1e592c0e9e8db(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v636, a0, v88, v90, v598);
																	v646 = bsl_r(v636, v645, v641);
																	v649 = v646;
																	break 'b134;
																} else {
																	v649 = v641;
																	break 'b134;
																}
															}
															v650 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, v630, v649, splat(4u32 as u32));
															v651 = ne64(v650, v96);
															v653 = and_r(v651, ne64(v650, v99));
															v656 = and_r(v653, ne64(v650, v102));
															v657 = and_r(v604, v656);
															v658 = any(&v657);
															if v658 {
																v660 = bsl_r(v657, splat(4294967295u32 as u32), v598);
																(v663, v664, v665) = (v657, 0u32, v660);
																'l146: loop {
																	v666 = any(&v663);
																	if v666 {
																		'b162: {
																			v668 = (v664 < 64u32);
																			if v668 {
																				v672 = bsl_r(v663, ceq_r(v665, splat(4294967295u32 as u32)), splat(if v668 { u32::MAX } else { 0 }));
																				v675 = v672;
																				break 'b162;
																			} else {
																				v675 = splat(if v668 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v676 = v675;
																		v677 = and_r(v663, v676);
																		v678 = any(&v677);
																		if v678 {
																			'b181: {
																				v683 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v664 as u32)), R([vdupq_n_u32(0); 1]))), v677);
																				v684 = v683;
																				v685 = clt_r(v684, v120);
																				v686 = v685;
																				v687 = and_r(v677, v686);
																				v688 = bic_r(v677, v686);
																				v689 = any(&v687);
																				if v689 {
																					'b187: {
																						v692 = lda_u32(v629, v687);
																						v695 = and_r(v631, clt_r(v684, splat(64u32 as u32)));
																						v696 = and_r(v687, v695);
																						v697 = bic_r(v687, v695);
																						v702 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v684)), R([vdupq_n_u32(0); 1]))), v696);
																						v703 = any(&v697);
																						if v703 {
																							v725 = ieca1e592c0e9e8db(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v697, a0, v88, v90, v684);
																							v726 = bsl_r(v697, v725, v702);
																							v729 = v726;
																							break 'b187;
																						} else {
																							v729 = v702;
																							break 'b187;
																						}
																					}
																					v730 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v687, a0, v692, v729, splat(4u32 as u32));
																					v706 = v730;
																					break 'b181;
																				} else {
																					v706 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v707 = bsl_w(v688, v96, v706);
																			v712 = and_r(v685, eq64(and_r(shrv64(v445, and_r(lo::<1, 2>(cat_w(v683, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v714 = and_r(v712, ne64(v707, v96));
																			v716 = and_r(v714, ne64(v707, v99));
																			v719 = and_r(v716, ne64(v707, v102));
																			v720 = and_r(v677, v719);
																			v721 = bsl_r(v720, v684, v665);
																			v722 = bic_r(v677, v447);
																			v723 = any(&v722);
																			if v723 {
																				v732 = v664.wrapping_add(1u32);
																				(v663, v664, v665) = (v722, v732, v721);
																				continue 'l146;
																			} else {
																				v483 = v721;
																				break 'b63;
																			}
																		} else {
																			v483 = v665;
																			break 'b63;
																		}
																	} else {
																		v483 = v665;
																		break 'b63;
																	}
																}
															} else {
																v483 = v598;
																break 'b63;
															}
														} else {
															v483 = v598;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v483, R([vdupq_n_u32(0); 1]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 1]))), v492);
											v499 = any(&v493);
											if v499 {
												v735 = ieca1e592c0e9e8db(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v736 = bsl_r(v493, v735, v498);
												v739 = v736;
												break 'b71;
											} else {
												v739 = v498;
												break 'b71;
											}
										}
										'b84: {
											v740 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v741 = add64(a0, splat64(180u64 as u64));
											v742 = lda_u32(v741, v462);
											v743 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v739, splat(2u32 as u32));
											{ let i = words1(iota(0)); stj_u64(v462, v743, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v745 = lda_u32(v741, v462);
											v746 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v745, v739, splat(3u32 as u32));
											v747 = lda_u32(v741, v462);
											v748 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v747, v739, splat(4u32 as u32));
											v749 = lda_u32(v741, v462);
											v750 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v749, v739, splat(5u32 as u32));
											v751 = ic3282dd6fd39ae69(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v739);
											v753 = eq64(v748, v102);
											v754 = and_r(v462, v753);
											v755 = any(&v754);
											if v755 {
												v757 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words1(iota(0)); stj_u32(v754, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v759 = i6c804dc719981e3f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v754, a0, a1, a4, v446, v88, v90, v739, v103, v757);
												v761 = cne_r(v759, splat(0u32 as u32));
												v762 = and_r(v754, v761);
												v763 = bsl_r(v762, v759, v448);
												v764 = orr_r(v447, v762);
												v765 = bic_r(v754, v764);
												v766 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
												v767 = bsl_r(v765, v766, v446);
												(v770, v771, v772, v773) = (v765, v764, v767, v763);
												break 'b84;
											} else {
												(v770, v771, v772, v773) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v774 = bic_r(v462, v770);
											v775 = bic_r(v774, v771);
											v776 = any(&v775);
											if v776 {
												'b113: {
													if v466 {
														v790 = bsl_r(v775, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v793 = v790;
														break 'b113;
													} else {
														v793 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v794 = ceq_r(v121, splat(4294967295u32 as u32));
												v795 = eq64(v748, v96);
												v797 = orr_r(v794, v795);
												v798 = bic_r(v775, v797);
												v799 = v793;
												v800 = bic_r(v798, v799);
												v802 = clt_r(v483, v119);
												v803 = bic_r(v800, v802);
												v806 = bsl_r(v798, bsl_r(v800, bsl_r(v803, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v808, v809, v810, v811, v812, v813, v814) = (v775, 0u32, v773, v771, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v815 = any(&v808);
														if v815 {
															v826 = clt_r(splat(v809 as u32), v751);
															v827 = and_r(v808, v826);
															v828 = any(&v827);
															if v828 {
																'b149: {
																	v831 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v832 = i80c426da4a875dae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v827, a0, v88, v90, a5, a7, v483, v739, splat(v809 as u32), v831);
																	v833 = ceq_r(v832, splat(0u32 as u32));
																	v836 = orr_r(v833, ceq_r(v832, splat(254u32 as u32)));
																	v837 = and_r(v827, v836);
																	v838 = bsl_r(v837, splat(8u32 as u32), v810);
																	v839 = orr_r(v811, v837);
																	v840 = bic_r(v827, v839);
																	v841 = any(&v840);
																	if v841 {
																		'b154: {
																			v844 = ceq_r(v832, splat(1u32 as u32));
																			v845 = v844;
																			v846 = and_r(v840, v845);
																			v847 = any(&v846);
																			if v847 {
																				v853 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v854 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v846, a1, a4, v772, v853);
																				v856 = bsl_r(v846, ceq_r(v854, splat(4294967295u32 as u32)), v844);
																				v859 = v856;
																				break 'b154;
																			} else {
																				v859 = v844;
																				break 'b154;
																			}
																		}
																		v860 = v859;
																		v861 = and_r(v840, v860);
																		v862 = bsl_r(v861, splat(if true { u32::MAX } else { 0 }), v812);
																		v864 = ceq_r(v832, splat(6u32 as u32));
																		v865 = and_r(v840, v864);
																		v866 = bsl_r(v865, splat(if true { u32::MAX } else { 0 }), v813);
																		(v850, v851) = (v862, v866);
																		break 'b149;
																	} else {
																		(v850, v851) = (v812, v813);
																		break 'b149;
																	}
																}
																if v841 {
																	v868 = v809.wrapping_add(1u32);
																	(v808, v809, v810, v811, v812, v813, v814) = (v840, v868, v838, v839, v850, v851, v832);
																	continue 'l125;
																} else {
																	(v817, v818, v819, v820, v821) = (v839, v838, v850, v851, v832);
																	break 'b137;
																}
															} else {
																(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
																break 'b137;
															}
														} else {
															(v817, v818, v819, v820, v821) = (v811, v810, v812, v813, v814);
															break 'b137;
														}
													}
													v822 = bic_r(v775, v817);
													v823 = any(&v822);
													if v823 {
														'b157: {
															v871 = v795;
															v872 = bic_r(v822, v871);
															v873 = any(&v872);
															if v873 {
																v876 = i1f2cbef78739ecbd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v872, a1, v750, v751);
																v877 = bsl_r(v872, v876, splat(4294967295u32 as u32));
																v880 = v877;
																break 'b157;
															} else {
																v880 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v881 = and_r(v822, v871);
															v882 = any(&v881);
															if v882 {
																(v891, v892, v893) = (v881, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v894 = any(&v891);
																		if v894 {
																			'b182: {
																				v915 = (v892 < 6u32);
																				if v915 {
																					v919 = bsl_r(v891, ceq_r(v893, splat(4294967295u32 as u32)), splat(if v915 { u32::MAX } else { 0 }));
																					v922 = v919;
																					break 'b182;
																				} else {
																					v922 = splat(if v915 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v923 = v922;
																			v924 = and_r(v891, v923);
																			v925 = any(&v924);
																			if v925 {
																				'b205: {
																					v931 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v892))) as u64)) as u64));
																					v932 = lda_u32(v931, v924);
																					v934 = ne64(cat_w(v932, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																					v935 = v934;
																					v936 = and_r(v924, v935);
																					v937 = any(&v936);
																					if v937 {
																						v940 = lda_u32(v931, v936);
																						v943 = bsl_r(v936, eq64(cat_w(v940, R([vdupq_n_u32(0); 1])), v750), v934);
																						v946 = v943;
																						break 'b205;
																					} else {
																						v946 = v934;
																						break 'b205;
																					}
																				}
																				v947 = v946;
																				v948 = and_r(v924, v947);
																				v949 = bsl_r(v948, splat(v892 as u32), v893);
																				v950 = bic_r(v924, v817);
																				v951 = any(&v950);
																				if v951 {
																					v953 = v892.wrapping_add(1u32);
																					(v891, v892, v893) = (v950, v953, v949);
																					continue 'l163;
																				} else {
																					v896 = v949;
																					break 'b175;
																				}
																			} else {
																				v896 = v893;
																				break 'b175;
																			}
																		} else {
																			v896 = v893;
																			break 'b175;
																		}
																	}
																	v897 = bic_r(v881, v817);
																	v899 = ceq_r(v896, splat(4294967295u32 as u32));
																	v900 = and_r(v897, v899);
																	v901 = bsl_r(v900, splat(7u32 as u32), v818);
																	v902 = orr_r(v817, v900);
																	v903 = bic_r(v897, v770);
																	v904 = bic_r(v903, v902);
																	v906 = orr_r(v819, v820);
																	v907 = and_r(v904, v906);
																	v908 = bsl_r(v907, splat(5u32 as u32), v901);
																	v909 = orr_r(v902, v907);
																	v910 = bic_r(v904, v770);
																	v911 = bic_r(v910, v909);
																	v912 = bsl_r(v911, splat(5u32 as u32), v449);
																	v913 = bsl_r(v911, v896, v821);
																	(v886, v887, v888, v889) = (v908, v909, v912, v913);
																	break 'b164;
																}
															} else {
																(v886, v887, v888, v889) = (v818, v817, v449, v821);
																break 'b164;
															}
														}
														'b178: {
															if v873 {
																v957 = eq64(v748, v99);
																v958 = and_r(v872, v957);
																v959 = bic_r(v872, v957);
																v962 = and_r(ceq_r(v793, R([vdupq_n_u32(0); 1])), v819);
																v963 = and_r(v958, v962);
																v964 = bsl_r(v963, splat(4u32 as u32), v886);
																v965 = orr_r(v887, v963);
																v966 = bic_r(v958, v770);
																v967 = bic_r(v966, v965);
																v968 = bic_r(v967, v799);
																v970 = bsl_r(v967, bsl_r(v968, splat(4u32 as u32), splat(1u32 as u32)), v888);
																v972 = ceq_r(v880, splat(4294967295u32 as u32));
																v973 = bic_r(v967, v972);
																v975 = bsl_r(v967, bsl_r(v973, v880, splat(255u32 as u32)), v889);
																v976 = bsl_r(v967, splat(1u32 as u32), splat(0u32 as u32));
																v977 = any(&v959);
																if v977 {
																	'b194: {
																		v989 = and_r(v820, v122);
																		v992 = orr_r(v819, and_r(v989, ceq_r(v125, R([vdupq_n_u32(0); 1]))));
																		v993 = v992;
																		v994 = bic_r(v959, v993);
																		v995 = any(&v994);
																		if v995 {
																			'b201: {
																				v998 = v122;
																				v999 = and_r(v994, v998);
																				v1000 = any(&v999);
																				if v1000 {
																					'b206: {
																						v1017 = eq64(v750, v92);
																						v1018 = v1017;
																						v1019 = bic_r(v999, v1018);
																						v1020 = any(&v1019);
																						if v1020 {
																							v1026 = i87aaac4434e50952(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1019, a0, v750);
																							v1027 = bsl_r(v1019, v1026, v1017);
																							v1030 = v1027;
																							break 'b206;
																						} else {
																							v1030 = v1017;
																							break 'b206;
																						}
																					}
																					v1031 = bsl_r(v999, v1030, v122);
																					v1023 = v1031;
																					break 'b201;
																				} else {
																					v1023 = v122;
																					break 'b201;
																				}
																			}
																			v1024 = bsl_r(v994, v1023, v992);
																			v1003 = v1024;
																			break 'b194;
																		} else {
																			v1003 = v992;
																			break 'b194;
																		}
																	}
																	v1006 = orr_r(v793, and_r(v1003, v451));
																	v1007 = bic_r(v959, v1006);
																	v1008 = v1003;
																	v1009 = bic_r(v1007, v1008);
																	v1012 = bsl_r(v959, bsl_r(v1007, bsl_r(v1009, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v970);
																	v1013 = bic_r(v959, v972);
																	v1015 = bsl_r(v959, bsl_r(v1013, v880, splat(255u32 as u32)), v975);
																	(v980, v981, v982, v983, v984) = (v965, v1012, v1015, v976, v964);
																	break 'b178;
																} else {
																	(v980, v981, v982, v983, v984) = (v965, v970, v975, v976, v964);
																	break 'b178;
																}
															} else {
																(v980, v981, v982, v983, v984) = (v887, v888, v889, splat(0u32 as u32), v886);
																break 'b178;
															}
														}
														v985 = bic_r(v822, v770);
														v986 = bic_r(v985, v980);
														v987 = any(&v986);
														if v987 {
															'b204: {
																v1033 = ceq_r(v981, splat(1u32 as u32));
																v1036 = orr_r(v1033, ceq_r(v981, splat(2u32 as u32)));
																v1037 = and_r(v986, v1036);
																v1038 = any(&v1037);
																if v1038 {
																	'b207: {
																		v1042 = ceq_r(v880, splat(4294967295u32 as u32));
																		v1043 = bic_r(v1037, v1042);
																		v1044 = any(&v1043);
																		if v1044 {
																			v1100 = ceq_r(v880, splat(2u32 as u32));
																			v1101 = bic_r(v1043, v1100);
																			v1103 = ceq_r(v880, splat(3u32 as u32));
																			v1104 = bic_r(v1101, v1103);
																			v1106 = ceq_r(v880, splat(6u32 as u32));
																			v1107 = bic_r(v1104, v1106);
																			v1111 = bsl_r(v1043, bsl_r(v1101, bsl_r(v1104, bsl_r(v1107, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1114 = v1111;
																			break 'b207;
																		} else {
																			v1114 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1116 = cne_r(v1114, splat(4294967295u32 as u32));
																		v1117 = and_r(v1037, v1116);
																		v1118 = any(&v1117);
																		if v1118 {
																			v1120 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1121 = i80c426da4a875dae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1117, a0, v88, v90, a5, a7, v483, v739, v1114, v1120);
																			v1123 = ceq_r(v1121, splat(1u32 as u32));
																			v1124 = and_r(v1117, v1123);
																			v1125 = any(&v1124);
																			if v1125 {
																				v1135 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1136 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1124, a1, a4, v772, v1135);
																				v1138 = cne_r(v1136, splat(4294967295u32 as u32));
																				v1139 = and_r(v1124, v1138);
																				v1140 = any(&v1139);
																				if v1140 {
																					'b233: {
																						v1148 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1136, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1139);
																						v1150 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1151 = clt_r(v1150, splat(6u32 as u32));
																						v1152 = v1151;
																						v1153 = and_r(v1139, v1152);
																						v1154 = any(&v1153);
																						if v1154 {
																							v1158 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1148.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1160 = ceq_r(v1150, splat(2u32 as u32));
																							v1161 = bic_r(v1153, v1160);
																							v1163 = ceq_r(v1150, splat(3u32 as u32));
																							v1164 = bic_r(v1161, v1163);
																							v1166 = ceq_r(v1150, splat(6u32 as u32));
																							v1167 = bic_r(v1164, v1166);
																							v1172 = bsl_r(v1153, ceq_r(v1158, bsl_r(v1161, bsl_r(v1164, bsl_r(v1167, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1151);
																							v1175 = v1172;
																							break 'b233;
																						} else {
																							v1175 = v1151;
																							break 'b233;
																						}
																					}
																					v1176 = v1175;
																					v1177 = and_r(v1139, v1176);
																					v1178 = bsl_r(v1177, v1148, splat(4294967295u32 as u32));
																					v1128 = v1178;
																					break 'b217;
																				} else {
																					v1128 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1128 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1128 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1130 = cne_r(v1128, splat(4294967295u32 as u32));
																		v1131 = and_r(v1037, v1130);
																		v1132 = bic_r(v1037, v1130);
																		v1133 = any(&v1131);
																		if v1133 {
																			v1181 = bsl_r(v1131, and_r(v1128, splat(255u32 as u32)), splat(255u32 as u32));
																			v1184 = v1181;
																			break 'b229;
																		} else {
																			v1184 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1189 = orr_r(ceq_r(and_r(v93, ceq_r(v880, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v793);
																	v1190 = and_r(v1132, v1189);
																	v1191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																	v1192 = bsl_r(v1190, v1191, splat(4294967295u32 as u32));
																	v1193 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																	v1194 = bsl_r(v1190, v1193, v1184);
																	v1195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																	{ let i = words1(iota(0)); stj_u32(v1190, add_r(v1195, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1047, v1048) = (v1192, v1194);
																	break 'b204;
																} else {
																	(v1047, v1048) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v772)), R([vdupq_n_u32(0); 1]))), v986, v981);
															v1058 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1058, v986, (lo::<1, 2>(v750)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v986, v751);
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1073 = orr_r(v982, R(core::array::from_fn(|r| vshlq_u32(v806.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1071, v986, orr_r(v1073, R(core::array::from_fn(|r| vshlq_u32(v983.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1081 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1082 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1081, v986, (lo::<1, 2>(v1082)));
															v1089 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
															sta_u32(v1089, v986, (lo::<1, 2>(v746)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v986, v1047);
															(v1199, v1200, v1201) = (v986, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1202 = any(&v1199);
																	if v1202 {
																		v1221 = clt_r(splat(v1200 as u32), v751);
																		v1222 = and_r(v1199, v1221);
																		v1223 = any(&v1222);
																		if v1223 {
																			'b232: {
																				v1226 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1227 = i80c426da4a875dae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1222, a0, v88, v90, a5, a7, v483, v739, splat(v1200 as u32), v1226);
																				v1228 = add_r(v772, splat(8u32 as u32));
																				v1230 = add_r(v1228, splat(4u32.wrapping_mul(v1200) as u32));
																				v1234 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1230)), R([vdupq_n_u32(0); 1])));
																				sta_u32(v1234, v1222, splat(0u32 as u32));
																				v1237 = ceq_r(v1227, splat(1u32 as u32));
																				v1238 = and_r(v1222, v1237);
																				v1239 = any(&v1238);
																				if v1239 {
																					v1242 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1243 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1238, a1, a4, v1230, v1242);
																					v1244 = cne_r(v1243, splat(4294967295u32 as u32));
																					v1247 = and_r(v1244, cge_r(v1243, v772));
																					v1248 = and_r(v1238, v1247);
																					v1249 = bic_r(v1238, v1247);
																					v1250 = bsl_r(v1248, splat(3u32 as u32), v1227);
																					v1255 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1243, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																					v1256 = lda_u32(v1255, v1248);
																					v1257 = bsl_r(v1248, v1256, splat(0u32 as u32));
																					v1258 = any(&v1249);
																					if v1258 {
																						v1301 = v1244;
																						v1302 = and_r(v1249, v1301);
																						v1303 = bic_r(v1249, v1301);
																						v1304 = bsl_r(v1302, splat(2u32 as u32), v1250);
																						v1305 = lda_u32(v1255, v1302);
																						v1306 = bsl_r(v1302, v1305, v1257);
																						v1307 = any(&v1303);
																						if v1307 {
																							'b240: {
																								v1311 = and_r(v93, cne_r(v880, splat(4294967295u32 as u32)));
																								v1314 = and_r(v1311, splat(if ((v1200 == 0u32)) { u32::MAX } else { 0 }));
																								v1315 = and_r(v1303, v1314);
																								v1316 = bic_r(v1303, v1314);
																								v1317 = any(&v1315);
																								if v1317 {
																									v1320 = bsl_r(v1315, splat(65535u32 as u32), v1306);
																									v1323 = v1320;
																									break 'b240;
																								} else {
																									v1323 = v1306;
																									break 'b240;
																								}
																							}
																							v1324 = any(&v1316);
																							if v1324 {
																								v1327 = ceq_r(v880, splat(4294967295u32 as u32));
																								v1328 = bic_r(v1316, v1327);
																								v1331 = orr_r(v1048, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1328, v880, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1334 = bsl_r(v1316, orr_r(v1331, splat(v1200.wrapping_shl(16u32 as u32) as u32)), v1323);
																								(v1261, v1262) = (v1304, v1334);
																								break 'b232;
																							} else {
																								(v1261, v1262) = (v1304, v1323);
																								break 'b232;
																							}
																						} else {
																							(v1261, v1262) = (v1304, v1306);
																							break 'b232;
																						}
																					} else {
																						(v1261, v1262) = (v1250, v1257);
																						break 'b232;
																					}
																				} else {
																					(v1261, v1262) = (v1227, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1263 = ceq_r(v1261, splat(2u32 as u32));
																			v1265 = orr_r(v1263, ceq_r(v1261, splat(4u32 as u32)));
																			v1268 = orr_r(v1265, ceq_r(v1261, splat(5u32 as u32)));
																			v1269 = and_r(v1222, v1268);
																			v1272 = bsl_r(v1269, orr_r(v1201, splat(1u32.wrapping_shl(v1200 as u32) as u32)), v1201);
																			sta_u32(v1234, v1222, v1261);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1222, v1262);
																			v1284 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1285 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1284, v1222, (lo::<1, 2>(v1285)));
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1230, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1292, v1222, (lo::<1, 2>(shr64(v1293, (32u64 as u32) % 64))));
																			v1298 = bic_r(v1222, v980);
																			v1299 = any(&v1298);
																			if v1299 {
																				v1337 = v1200.wrapping_add(1u32);
																				(v1199, v1200, v1201) = (v1298, v1337, v1272);
																				continue 'l208;
																			} else {
																				v1204 = v1272;
																				break 'b220;
																			}
																		} else {
																			v1204 = v1201;
																			break 'b220;
																		}
																	} else {
																		v1204 = v1201;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v772, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v986, v1204);
																v1214 = bsl_r(v986, add_r(v772, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v751))), v772);
																v1216 = ne64(v748, v96);
																v1217 = and_r(v986, v1216);
																v1218 = bsl_r(v1217, splat(if false { u32::MAX } else { 0 }), v451);
																(v780, v781, v782, v783, v784, v785) = (v980, v1214, v984, v981, v982, v1218);
																break 'b104;
															}
														} else {
															(v780, v781, v782, v783, v784, v785) = (v980, v772, v984, v981, v982, v451);
															break 'b104;
														}
													} else {
														(v780, v781, v782, v783, v784, v785) = (v817, v772, v818, v449, v821, v451);
														break 'b104;
													}
												}
											} else {
												(v780, v781, v782, v783, v784, v785) = (v771, v772, v773, v449, v450, v451);
												break 'b104;
											}
										}
										v786 = bic_r(v462, v780);
										v787 = any(&v786);
										if v787 {
											v1340 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v786, v1340, v487, v781, v780, v782, v783, v784, v785);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v780, v781, v782);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1343 = and_r(v457, v218);
									v1344 = any(&v1343);
									if v1344 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1343, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1343, splat(0u32 as u32));
										v1394 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
										sta_u32(v232, v1343, v1394);
										v1396 = bsl_r(v1343, splat(0u32 as u32), v456);
										v1397 = orr_r(v454, v1343);
										(v1400, v1401) = (v1397, v1396);
										break 'b60;
									} else {
										(v1400, v1401) = (v454, v456);
										break 'b60;
									}
								}
								v1402 = bic_r(v457, v1400);
								v1403 = any(&v1402);
								if v1403 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 1]))), v1402, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1402, splat(4294967295u32 as u32));
									(v1448, v1449, v1450, v1451, v1452) = (v1402, 0u32, v1401, v1400, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1453 = any(&v1448);
											if v1453 {
												v1462 = clt_r(splat(v1449 as u32), v127);
												v1463 = and_r(v1448, v1462);
												v1464 = any(&v1463);
												if v1464 {
													'b96: {
														v1468 = i48572d7a11f34cb2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1463, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1449 as i64)) as u64));
														v1470 = ceq_r(v1468, splat(4294967295u32 as u32));
														v1471 = and_r(v1463, v1470);
														v1472 = bsl_r(v1471, splat(8u32 as u32), v1450);
														v1473 = orr_r(v1451, v1471);
														v1474 = bic_r(v1463, v1473);
														v1475 = any(&v1474);
														if v1475 {
															'b105: {
																v1478 = cat_w(v1468, R([vdupq_n_u32(0); 1]));
																v1479 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1480 = icb3a209fa0db47a7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1474, a0, v88, v1478, v1479);
																v1481 = add_r(v455, splat(8u32 as u32));
																v1483 = add_r(v1481, splat(4u32.wrapping_mul(v1449) as u32));
																v1485 = ceq_r(v1480, splat(1u32 as u32));
																v1486 = and_r(v1474, v1485);
																v1487 = bic_r(v1474, v1485);
																v1488 = any(&v1486);
																if v1488 {
																	v1497 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1498 = i6980326f0bbfdfc8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1486, a1, a4, v455, v1497);
																	v1500 = ceq_r(v1498, splat(4294967295u32 as u32));
																	v1501 = and_r(v1486, v1500);
																	v1502 = bsl_r(v1501, splat(6u32 as u32), v1472);
																	v1503 = orr_r(v1473, v1501);
																	v1504 = bic_r(v1486, v1503);
																	v1505 = bsl_r(v1504, splat(2u32 as u32), v1480);
																	v1511 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1498, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1504);
																	v1512 = bsl_r(v1504, v1511, splat(0u32 as u32));
																	(v1515, v1516, v1517, v1518) = (v1505, v1502, v1503, v1512);
																	break 'b105;
																} else {
																	(v1515, v1516, v1517, v1518) = (v1480, v1472, v1473, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1520 = ceq_r(v1515, splat(6u32 as u32));
															v1521 = and_r(v1487, v1520);
															v1522 = bic_r(v1487, v1520);
															v1523 = bsl_r(v1521, splat(6u32 as u32), v1516);
															v1524 = orr_r(v1517, v1521);
															v1526 = ceq_r(v1515, splat(0u32 as u32));
															v1527 = and_r(v1522, v1526);
															v1528 = bsl_r(v1527, splat(8u32 as u32), v1523);
															v1529 = orr_r(v1524, v1527);
															v1530 = bic_r(v1474, v1529);
															v1531 = any(&v1530);
															if v1531 {
																v1535 = bsl_r(v1530, orr_r(v1452, splat(1u32.wrapping_shl(v1449 as u32) as u32)), v1452);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1483)), R([vdupq_n_u32(0); 1]))), v1530, v1515);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1530, v1518);
																v1551 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1552 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1551, v1530, (lo::<1, 2>(v1552)));
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1483, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1530, (lo::<1, 2>(shr64(v1560, (32u64 as u32) % 64))));
																(v1491, v1492, v1493) = (v1529, v1528, v1535);
																break 'b96;
															} else {
																(v1491, v1492, v1493) = (v1529, v1528, v1452);
																break 'b96;
															}
														} else {
															(v1491, v1492, v1493) = (v1473, v1472, v1452);
															break 'b96;
														}
													}
													v1494 = bic_r(v1463, v1491);
													v1495 = any(&v1494);
													if v1495 {
														v1567 = v1449.wrapping_add(1u32);
														(v1448, v1449, v1450, v1451, v1452) = (v1494, v1567, v1492, v1491, v1493);
														continue 'l69;
													} else {
														(v1455, v1456, v1457) = (v1491, v1493, v1492);
														break 'b80;
													}
												} else {
													(v1455, v1456, v1457) = (v1451, v1452, v1450);
													break 'b80;
												}
											} else {
												(v1455, v1456, v1457) = (v1451, v1452, v1450);
												break 'b80;
											}
										}
										v1458 = bic_r(v1402, v1455);
										v1459 = any(&v1458);
										if v1459 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1458, v1456);
											v1576 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
											sta_u32(v232, v1458, v1576);
											v1578 = bsl_r(v1458, splat(0u32 as u32), v1457);
											v84 = v1578;
											break 'b5;
										} else {
											v84 = v1457;
											break 'b5;
										}
									}
								} else {
									v84 = v1401;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = i3d27aea74bf9a851(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `one_chunk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c72cdd3d56186bc(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c750f538eb64663(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: i64;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v203: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: i64;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v306: R<2>;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v302: R<1>;
	let mut v304: R<2>;
	'b5: {
		v2 = k;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = (l64(a1)[first(&v2) & 7] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v2, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v44 = ceq_r(a5, splat(0u32 as u32));
			v45 = and_r(v2, v44);
			v46 = bic_r(v2, v45);
			v47 = any(&v46);
			if v47 {
				v54 = ceq_r(a3, splat(6u32 as u32));
				v55 = and_r(v46, v54);
				v56 = add64(a1, splat64(16u64 as u64));
				v57 = lda_u64(v56, v55);
				v58 = ceq_r(a5, splat(1u32 as u32));
				v59 = v58;
				v60 = bic_r(v55, v59);
				v64 = lda_u32(add64(v57, cat_w(bsl_r(v60, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
				v66 = bsl_w(v55, cat_w(v64, R([vdupq_n_u32(0); 1])), a2);
				v67 = orr_r(v45, v55);
				v68 = bic_r(v46, v67);
				v69 = any(&v68);
				if v69 {
					'b10: {
						v72 = cle_r(a3, splat(1u32 as u32));
						v73 = ceq_r(a5, splat(2u32 as u32));
						v75 = and_r(v72, v73);
						v76 = and_r(v68, v75);
						v77 = any(&v76);
						if v77 {
							v81 = lda_u64(add64(a1, splat64(24u64 as u64)), v76);
							v82 = add64(a1, splat64(8u64 as u64));
							v83 = lda_u64(v82, v76);
							v84 = add64(a1, splat64(40u64 as u64));
							v85 = lda_u64(v82, v76);
							v86 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v76, v83, v84, v85, a4);
							v91 = lda_u32(add64(v81, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v86)), R([vdupq_n_u32(0); 1]))), v76);
							v97 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v91, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 1]))), v76);
							v99 = bsl_w(v76, cat_w(v97, R([vdupq_n_u32(0); 1])), v66);
							v100 = orr_r(v67, v76);
							(v103, v104) = (v100, v99);
							break 'b10;
						} else {
							(v103, v104) = (v67, v66);
							break 'b10;
						}
					}
					v105 = bic_r(v68, v103);
					v106 = any(&v105);
					if v106 {
						'b15: {
							v108 = ceq_r(a3, splat(0u32 as u32));
							v109 = ceq_r(a5, splat(3u32 as u32));
							v111 = and_r(v108, v109);
							v112 = and_r(v105, v111);
							v113 = any(&v112);
							if v113 {
								v116 = add64(a1, splat64(8u64 as u64));
								v117 = lda_u64(v116, v112);
								v118 = add64(a1, splat64(40u64 as u64));
								v119 = lda_u64(v116, v112);
								v120 = ifdf0b07222d4e31a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v112, v117, v118, v119, a4);
								v122 = bsl_w(v112, cat_w(v120, R([vdupq_n_u32(0); 1])), v104);
								v123 = orr_r(v103, v112);
								(v126, v127) = (v123, v122);
								break 'b15;
							} else {
								(v126, v127) = (v103, v104);
								break 'b15;
							}
						}
						v128 = bic_r(v105, v126);
						v129 = any(&v128);
						if v129 {
							'b20: {
								v133 = and_r(v108, ceq_r(a5, splat(4u32 as u32)));
								v134 = and_r(v128, v133);
								v135 = any(&v134);
								if v135 {
									v138 = add64(a1, splat64(8u64 as u64));
									v139 = lda_u64(v138, v134);
									v140 = add64(a1, splat64(40u64 as u64));
									v141 = lda_u64(v138, v134);
									v142 = i376c2797be5913fb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v134, v139, v140, v141, a4);
									v144 = bsl_w(v134, cat_w(v142, R([vdupq_n_u32(0); 1])), v127);
									v145 = orr_r(v126, v134);
									(v148, v149) = (v145, v144);
									break 'b20;
								} else {
									(v148, v149) = (v126, v127);
									break 'b20;
								}
							}
							v150 = bic_r(v128, v148);
							v151 = any(&v150);
							if v151 {
								'b25: {
									v153 = ceq_r(a3, splat(2u32 as u32));
									v154 = ceq_r(a3, splat(3u32 as u32));
									v157 = and_r(orr_r(v153, v154), v58);
									v158 = and_r(v150, v157);
									v159 = any(&v158);
									if v159 {
										v162 = add64(a1, splat64(8u64 as u64));
										v163 = lda_u64(v162, v158);
										v164 = add64(a1, splat64(40u64 as u64));
										v165 = lda_u64(v162, v158);
										v166 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v158, v163, v164, v165, a4);
										v168 = ceq_r(v166, splat(4294967295u32 as u32));
										v169 = bic_r(v158, v168);
										v170 = bsl_r(v169, v166, splat(4294967295u32 as u32));
										v172 = ceq_r(v170, splat(4294967295u32 as u32));
										v173 = bic_r(v158, v172);
										v174 = ((-1i64 as i32) as i64);
										v177 = bsl_w(v158, bsl_w(v173, cat_w(v170, R([vdupq_n_u32(0); 1])), splat64(v174 as u64)), v149);
										v178 = orr_r(v148, v158);
										(v181, v182) = (v178, v177);
										break 'b25;
									} else {
										(v181, v182) = (v148, v149);
										break 'b25;
									}
								}
								v183 = bic_r(v150, v181);
								v184 = any(&v183);
								if v184 {
									'b30: {
										v187 = and_r(v153, v73);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											v193 = lda_u64(add64(a1, splat64(24u64 as u64)), v188);
											v194 = add64(a1, splat64(8u64 as u64));
											v195 = lda_u64(v194, v188);
											v196 = add64(a1, splat64(40u64 as u64));
											v197 = lda_u64(v194, v188);
											v198 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v188, v195, v196, v197, a4);
											v203 = lda_u32(add64(v193, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v198)), R([vdupq_n_u32(0); 1]))), v188);
											v212 = lda_u32(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v203, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 1]))), v188);
											v214 = bsl_w(v188, cat_w(v212, R([vdupq_n_u32(0); 1])), v182);
											v215 = orr_r(v181, v188);
											(v218, v219) = (v215, v214);
											break 'b30;
										} else {
											(v218, v219) = (v181, v182);
											break 'b30;
										}
									}
									v220 = bic_r(v183, v218);
									v221 = any(&v220);
									if v221 {
										'b37: {
											v224 = and_r(v154, v109);
											v225 = and_r(v220, v224);
											v226 = any(&v225);
											if v226 {
												'b38: {
													v229 = add64(a1, splat64(8u64 as u64));
													v230 = lda_u64(v229, v225);
													v231 = add64(a1, splat64(40u64 as u64));
													v232 = lda_u64(v229, v225);
													v233 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v225, v230, v231, v232, a4);
													v235 = ceq_r(v233, splat(4294967295u32 as u32));
													v236 = bic_r(v225, v235);
													v237 = bsl_r(v236, v233, splat(4294967295u32 as u32));
													v239 = ceq_r(v237, splat(4294967295u32 as u32));
													v240 = bic_r(v225, v239);
													v241 = ((-1i64 as i32) as i64);
													v242 = any(&v240);
													if v242 {
														v250 = i4b034d7dde47fd12(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v240, a1, v237, a4);
														v251 = bsl_w(v240, v250, splat64(v241 as u64));
														v254 = v251;
														break 'b38;
													} else {
														v254 = splat64(v241 as u64);
														break 'b38;
													}
												}
												v255 = bsl_w(v225, v254, v219);
												v256 = orr_r(v218, v225);
												(v245, v246) = (v256, v255);
												break 'b37;
											} else {
												(v245, v246) = (v218, v219);
												break 'b37;
											}
										}
										v247 = bic_r(v220, v245);
										v248 = any(&v247);
										if v248 {
											'b43: {
												v260 = and_r(ceq_r(a3, splat(4u32 as u32)), v73);
												v261 = and_r(v247, v260);
												v262 = any(&v261);
												if v262 {
													v265 = lda_u64(v56, v261);
													v270 = lda_u32(add64(v265, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v261);
													v272 = bsl_w(v261, cat_w(v270, R([vdupq_n_u32(0); 1])), v246);
													v273 = orr_r(v245, v261);
													(v276, v277) = (v273, v272);
													break 'b43;
												} else {
													(v276, v277) = (v245, v246);
													break 'b43;
												}
											}
											v278 = bic_r(v247, v276);
											v279 = any(&v278);
											if v279 {
												'b50: {
													v283 = and_r(ceq_r(a3, splat(5u32 as u32)), v73);
													v284 = and_r(v278, v283);
													v285 = any(&v284);
													if v285 {
														v288 = fla((cx.fp as u64).wrapping_add(1536), 8);
														{ let i = words1(iota(0)); stj_u64(v284, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v290 = i7adebde0e22ec7a2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v284, a1, a4, v288);
														v291 = v290;
														v292 = and_r(v284, v291);
														v293 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
														v294 = bsl_w(v292, v293, v277);
														v295 = orr_r(v276, v292);
														v296 = bic_r(v284, v295);
														v297 = any(&v296);
														if v297 {
															v306 = lda_u64(v56, v296);
															v313 = lda_u32(add64(v306, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v296);
															v315 = bsl_w(v296, cat_w(v313, R([vdupq_n_u32(0); 1])), v294);
															v316 = orr_r(v295, v296);
															(v300, v301) = (v316, v315);
															break 'b50;
														} else {
															(v300, v301) = (v295, v294);
															break 'b50;
														}
													} else {
														(v300, v301) = (v276, v277);
														break 'b50;
													}
												}
												v302 = bic_r(v278, v300);
												v304 = bsl_w(v302, cat_w(a4, R([vdupq_n_u32(0); 1])), v301);
												v51 = v304;
												break 'b5;
											} else {
												v51 = v277;
												break 'b5;
											}
										} else {
											v51 = v246;
											break 'b5;
										}
									} else {
										v51 = v219;
										break 'b5;
									}
								} else {
									v51 = v182;
									break 'b5;
								}
							} else {
								v51 = v149;
								break 'b5;
							}
						} else {
							v51 = v127;
							break 'b5;
						}
					} else {
						v51 = v104;
						break 'b5;
					}
				} else {
					v51 = v66;
					break 'b5;
				}
			} else {
				v51 = a2;
				break 'b5;
			}
		} else {
			v49 = ifa5ad1dce35087ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v32, v36, a2, a3, a4, a5);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

