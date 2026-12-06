//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5b3f0fbfaacf34e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<2>;
	let mut v132: R<4>;
	let mut v134: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<2>;
	let mut v179: u64;
	let mut v181: R<2>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words2(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((cx.fp as u64).wrapping_add(22016), 36);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					{ let i = words2(iota(0)); stj_u32(v8, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22016).wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								i8af871d4916adf9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v161, v120, (lo::<2, 4>(v169)), v132);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
									continue 'l22;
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
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v181 = ld_u32(((cx.fp as u64).wrapping_add(22016).wrapping_add((v179 as u64))) as *const u8, iota(0), 36);
							v182 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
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
				}
			}
		}
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5b661b52209bd761(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = (((base_on(&v35, (a4.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = cne_r(v44, splat(v48 as u32));
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `runs_net_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5bb59a85d1c98932(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i2b11162b33ac0135(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5be5dbe4134e5ab2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v95: bool;
	let mut v86: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i397b1db4d8437467(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = iaf13de9f0e1074d4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i84d4cbb8a2eff899(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla((cx.fp as u64).wrapping_add(8448), 368);
				v54 = fla((cx.fp as u64).wrapping_add(20224), 368);
				id5dceb842ba10d1c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, splat(v22 as u32), v20, a2, v24);
				v56 = fla((cx.fp as u64).wrapping_add(52224), 368);
				cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(52224), &v50, 368);
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(20224), &v50, 368);
				v59 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											'b21: {
												v95 = (v82 < v24);
												if v95 {
													v98 = bsl_r(v81, v83, splat(if v95 { u32::MAX } else { 0 }));
													v101 = v98;
													break 'b21;
												} else {
													v101 = splat(if v95 { u32::MAX } else { 0 });
													break 'b21;
												}
											}
											v102 = v101;
											v103 = and_r(v81, v102);
											v104 = any(&v103);
											if v104 {
												v107 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, add64(v53, splat64(184u64 as u64)), v63, splat(v82 as u32));
												v108 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, v20, a2, v82);
												v110 = bsl_r(v103, eq64(v107, v108), v83);
												v111 = bic_r(v103, v64);
												v112 = any(&v111);
												if v112 {
													v115 = v82.wrapping_add(1u32);
													(v81, v82, v83) = (v111, v115, v110);
													continue 'l15;
												} else {
													v86 = v110;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v118 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
										(v62, v63, v64, v65) = (v92, v118, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c33895ba689a142(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v134: R<2>;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v223: u32;
	let mut v225: R<2>;
	let mut v227: u32;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v305: bool;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v454: u32;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v347: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v376: R<2>;
	let mut v377: u32;
	let mut v370: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v324: u32;
	let mut v327: R<4>;
	let mut v378: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v483: u32;
	let mut v484: u64;
	let mut v485: R<4>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v504: R<2>;
	let mut v510: R<2>;
	let mut v516: R<2>;
	let mut v522: R<2>;
	let mut v524: R<4>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v530: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v337: R<4>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v546: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v380: R<2>;
	let mut v382: u32;
	let mut v384: R<4>;
	let mut v389: R<4>;
	let mut v390: i32;
	let mut v394: R<2>;
	let mut v417: bool;
	let mut v413: R<2>;
	let mut v551: R<2>;
	let mut v553: R<4>;
	let mut v558: R<2>;
	let mut v564: R<2>;
	let mut v581: R<2>;
	let mut v585: R<2>;
	let mut v586: R<4>;
	let mut v589: R<2>;
	let mut v590: u32;
	let mut v408: u32;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v569: u32;
	let mut v570: u64;
	let mut v571: R<4>;
	let mut v573: R<2>;
	let mut v591: bool;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v419: R<2>;
	let mut v422: R<4>;
	let mut v579: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v443: u32;
	let mut v603: R<4>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v609: u32;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v624: R<2>;
	let mut v626: R<4>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v638: u32;
	let mut v639: u64;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v664: u32;
	let mut v665: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v669: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(7936);
	v79 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v88 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v14, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v106 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v111 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v106, splat(v111 as u32));
			v113 = v112;
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b8: {
					v118 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v119 = (v118 != 0u32);
					if v119 {
						v134 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v130 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v132 = bsl_r(v114, splat(if ((v130 != 0u32)) { u32::MAX } else { 0 }), splat(if v119 { u32::MAX } else { 0 }));
						v134 = v132;
						break 'b8;
					}
				}
				v135 = bsl_r(v114, v134, v112);
				v122 = v135;
				break 'b7;
			} else {
				v122 = v112;
				break 'b7;
			}
		}
		v123 = v122;
		v124 = and_r(v14, v123);
		v125 = bic_r(v14, v124);
		v126 = any(&v125);
		if v126 {
			v138 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v139 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v138);
			v141 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v141);
			v144 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v145 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v144);
			v147 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v148 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v147);
			v150 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v151 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v150);
			v153 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v154 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v125, v78, v153);
			v155 = v151.wrapping_add(324u64);
			v156 = (((v155 as u64)) as *const u32).read_unaligned();
			v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v106), splat(3u32 as u32))));
			v163 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v125, v160), 1);
			v166 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v167 = and_r(v125, v166);
			v168 = orr_r(v124, v167);
			v169 = bic_r(v125, v168);
			v170 = any(&v169);
			if v170 {
				v173 = (((v95 as u64)) as *const u32).read_unaligned();
				v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = i0c14940c01a64901(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v169, v139, v148, v151, v106, v173);
				v177 = i429dc1c074671160(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v169, v139, v148, v151, v106, v173, v175);
				v178 = cne_r(v177, splat(4294967295u32 as u32));
				v180 = and_r(v178, cne_r(v177, splat(4294967294u32 as u32)));
				v182 = and_r(v180, cne_r(v177, splat(4294967293u32 as u32)));
				v186 = ceq_r(and_r(v182, cne_r(v177, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v187 = and_r(v169, v186);
				v188 = orr_r(v168, v187);
				v189 = bic_r(v169, v188);
				v190 = any(&v189);
				if v190 {
					'b19: {
						v193 = (((v155 as u64)) as *const u32).read_unaligned();
						v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v193 as u32), v106), splat(0u32 as u32))));
						v200 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v189, v197), 1);
						v201 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v139, v200, v173);
						v202 = and_r(v163, splat(268435455u32 as u32));
						v203 = add_r(v201, splat(8u32 as u32));
						v206 = ld_u32((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v189, v203), 1);
						v207 = (cx.fp as u64).wrapping_add(23552);
						v208 = v92.wrapping_add(56u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v209);
						v211 = v92.wrapping_add(60u64);
						v212 = (((v211 as u64)) as *const u32).read_unaligned();
						v213 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v212);
						v215 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v216 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v78, v215);
						v217 = (cx.fp as u64).wrapping_add(25344);
						i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v92, v210, v213, 5u32, v175, 2u32, v216);
						v219 = (cx.fp as u64).wrapping_add(36864);
						core::ptr::copy((v219 as u64) as *const u8, (v217 as u64) as *mut u8, 56);
						core::ptr::copy((v217 as u64) as *const u8, (v207 as u64) as *mut u8, 56);
						v223 = (((v217.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v225 = add_r(splat(v175.wrapping_mul(8u32) as u32), v177);
						v227 = (((v148.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v230 = add_r(add_r(splat(v227 as u32), mul_r(splat(128u32 as u32), v225)), splat(8u32 as u32));
						v233 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v189, v230), 1);
						v234 = cne_r(v233, splat(0u32 as u32));
						v235 = id4ecb20dffc7f138(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v189, v139, v148, v151, v106, v173);
						v237 = cne_r(v235, splat(4294967295u32 as u32));
						v238 = and_r(v189, v237);
						v239 = any(&v238);
						if v239 {
							v242 = i94eb9979b0e8bd33(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v238, splat64(v78 as u64), v139, v142, v145, v148, v207, v151, v154, v106, v173, v175);
							v244 = ceq_r(v242, splat(4294967295u32 as u32));
							v245 = and_r(v238, v244);
							v246 = orr_r(v188, v245);
							v247 = bic_r(v238, v246);
							v248 = any(&v247);
							if v248 {
								'b25: {
									v255 = mul_r(splat(4u32 as u32), v242);
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(2u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v258), 1);
									v262 = cat_w(v261, R([vdupq_n_u32(0); 2]));
									v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(1u32 as u32))));
									v268 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v265), 1);
									v271 = add64(v262, sx64(v268));
									v272 = cne_r(v202, splat(268435455u32 as u32));
									v275 = and_r(v272, cne_r(v202, splat(268435454u32 as u32)));
									v276 = and_r(v247, v275);
									v277 = any(&v276);
									if v277 {
										v280 = add_r(splat(5u32 as u32), v177);
										v284 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v276, v280), 4);
										v285 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v276, v78, v284);
										(v303, v304) = (v276, 0u32);
										'l24: loop {
											'b36: {
												v305 = any(&v303);
												if v305 {
													v313 = clt_r(splat(v304 as u32), v206);
													v314 = and_r(v303, v313);
													v315 = any(&v314);
													if v315 {
														v318 = i563ce99bbb777998(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v314, v78, v139, v142, v145, v148, v207, v151, v106, v201, v304);
														i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v314, v285, v202, splat(v304 as u32), v318);
														v320 = bic_r(v314, v246);
														v321 = any(&v320);
														if v321 {
															v324 = v304.wrapping_add(1u32);
															(v303, v304) = (v320, v324);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v307 = bic_r(v276, v246);
												v308 = v234;
												v309 = and_r(v307, v308);
												v310 = any(&v309);
												if v310 {
													v327 = i0d4e0de7124bbb5b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v78, v139, v148, v207, v151, v106);
													i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v285, v202, v206, v327);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v332 = eq64(v262, splat64((0i64 as i64) as u64));
											v333 = bic_r(v307, v332);
											v335 = bsl_r(v333, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v337 = lda_u64(add64(v285, splat64(600u64 as u64)), v307);
											v342 = add64(v285, add64(v337, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2]))));
											v343 = v335;
											sta_u32(v342, v307, v343);
											i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v307, v285, v202, v343);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v290 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v255, splat(3u32 as u32))));
								v293 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v247, v290), 1);
								v294 = eq64(v262, v271);
								v297 = orr_r(v294, ceq_r(v293, splat(268435455u32 as u32)));
								v298 = and_r(v247, v297);
								v299 = orr_r(v246, v298);
								v300 = bic_r(v247, v299);
								v301 = any(&v300);
								if v301 {
									'b45: {
										v347 = id4ecb20dffc7f138(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v300, v139, v148, v151, v106, v173);
										v351 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v347), splat(4u32 as u32))));
										v354 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v300, v351), 1);
										v356 = add_r(splat(5u32 as u32), and_r(v354, splat(7)));
										v360 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v300, v356), 4);
										v361 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v300, v78, v360);
										v363 = lt64s(splat64((0i64 as i64) as u64), v262);
										v364 = and_r(v300, v363);
										v365 = any(&v364);
										if v365 {
											(v376, v377) = (v364, 0u32);
											'l44: loop {
												'b58: {
													v378 = any(&v376);
													if v378 {
														v397 = clt_r(splat(v377 as u32), v206);
														v398 = and_r(v376, v397);
														v399 = any(&v398);
														if v399 {
															v402 = i563ce99bbb777998(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v398, v78, v139, v142, v145, v148, v207, v151, v106, v201, v377);
															i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v398, v361, v293, splat(v377 as u32), v402);
															v404 = bic_r(v398, v299);
															v405 = any(&v404);
															if v405 {
																v408 = v377.wrapping_add(1u32);
																(v376, v377) = (v404, v408);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v380 = bic_r(v364, v299);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v380, v361, v293, v206, v262);
												v382 = ((-1i64 as i32) as u32);
												v384 = lda_u64(add64(v361, splat64(600u64 as u64)), v380);
												v389 = add64(v361, add64(v384, cat_w(mul_r(splat(4u32 as u32), v293), R([vdupq_n_u32(0); 2]))));
												v390 = (v382 as i32);
												sta_u32(v389, v380, splat(v390 as u32));
												i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v380, v361, v293, splat(v390 as u32));
												v394 = bsl_r(v380, add_r(v293, splat(1u32 as u32)), v293);
												v370 = v394;
												break 'b45;
											}
										} else {
											v370 = v293;
											break 'b45;
										}
									}
									'b60: {
										v372 = lt64s(splat64((0i64 as i64) as u64), v271);
										v373 = and_r(v300, v372);
										v374 = any(&v373);
										if v374 {
											(v415, v416) = (v373, 0u32);
											'l59: loop {
												'b73: {
													v417 = any(&v415);
													if v417 {
														v432 = clt_r(splat(v416 as u32), v206);
														v433 = and_r(v415, v432);
														v434 = any(&v433);
														if v434 {
															v437 = i563ce99bbb777998(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v433, v78, v139, v142, v145, v148, v207, v151, v106, v201, v416);
															i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v433, v361, v370, splat(v416 as u32), v437);
															v439 = bic_r(v433, v299);
															v440 = any(&v439);
															if v440 {
																v443 = v416.wrapping_add(1u32);
																(v415, v416) = (v439, v443);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v419 = bic_r(v373, v299);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v419, v361, v370, v206, v271);
												v422 = lda_u64(add64(v361, splat64(600u64 as u64)), v419);
												sta_u32(add64(v361, add64(v422, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 2])))), v419, splat((1i64 as i32) as u32));
												i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v419, v361, v370, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v413 = orr_r(v299, v300);
									v251 = v413;
									break 'b19;
								} else {
									v251 = v299;
									break 'b19;
								}
							} else {
								v251 = v246;
								break 'b19;
							}
						} else {
							v251 = v188;
							break 'b19;
						}
					}
					v252 = bic_r(v189, v251);
					v253 = any(&v252);
					if v253 {
						v447 = ceq_r(v202, splat(268435455u32 as u32));
						v448 = and_r(v252, v447);
						v449 = orr_r(v251, v448);
						v450 = bic_r(v252, v449);
						v451 = any(&v450);
						if v451 {
							'b39: {
								v454 = (((v155 as u64)) as *const u32).read_unaligned();
								v458 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v454 as u32), v106), splat(2u32 as u32))));
								v461 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v450, v458), 1);
								v463 = v461;
								v464 = ieab9781089b6e6bb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v450, v139, v148, v151, v106, v173, v175);
								v465 = ie03143d36e2a31bc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v450, v78, v139, v142, v145, v148, v207, v151, v154, v106, v201, v464, v173, v175);
								v467 = and_r(v234, splat(if ((v223 != 0u32)) { u32::MAX } else { 0 }));
								v468 = v467;
								v469 = and_r(v450, v468);
								v470 = any(&v469);
								if v470 {
									v473 = fla((cx.fp as u64).wrapping_add(28160), 128);
									v474 = ib6aa31775c618d2b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v469, splat64(v78 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v151 as u64), v106, v201, v473);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v477 = v463;
								v479 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v477.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v480 = and_r(v450, v479);
								v481 = any(&v480);
								if v481 {
									'b61: {
										v483 = (((v208 as u64)) as *const u32).read_unaligned();
										v484 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v480, v78, v483);
										v485 = fla((cx.fp as u64).wrapping_add(33280), 176);
										cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v480, 176);
										v487 = mul_r(splat(8u32 as u32), v176);
										v490 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(2u32 as u32))));
										v492 = add64(splat64(v148 as u64), cat_w(v490, R([vdupq_n_u32(0); 2])));
										v493 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v480, v490), 1);
										v494 = iaff4e12d779ccb81(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v480, v485, splat64(v154 as u64), v465, v206, v493);
										v495 = mul_r(splat(8u32 as u32), v202);
										v498 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(0u32 as u32))));
										{ let i = words2(v498); stj_u32(v480, v176, |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v504 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(1u32 as u32))));
										{ let i = words2(v504); stj_u32(v480, v494, |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v510 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(2u32 as u32))));
										{ let i = words2(v510); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v516 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(3u32 as u32))));
										{ let i = words2(v516); stj_u32(v480, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v522 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(4u32 as u32))));
										v524 = add64(splat64(v484 as u64), cat_w(v522, R([vdupq_n_u32(0); 2])));
										v525 = and_r(v480, v468);
										v526 = bic_r(v480, v468);
										v527 = any(&v525);
										if v527 {
											v534 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v525, v490), 1);
											v537 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(1u32 as u32))));
											v540 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v525, v537), 1);
											v542 = i7efa1d5c242e3b8f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, v78, v534, v494, sub_r(v540, splat(1u32 as u32)));
											v543 = lo::<2, 4>(v542);
											v546 = v543;
											break 'b61;
										} else {
											v546 = splat(v57 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v522); stj_u32(v480, bsl_r(v526, splat(0u32 as u32), v546), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v551 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(5u32 as u32))));
										v553 = add64(splat64(v484 as u64), cat_w(v551, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v551); stj_u32(v480, bsl_r(v526, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v558 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(6u32 as u32))));
										{ let i = words2(v558); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v564 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v495, splat(7u32 as u32))));
										{ let i = words2(v564); stj_u32(v480, splat(0u32 as u32), |j| ((0u64.wrapping_add((v484 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v527 {
											v569 = (((v211 as u64)) as *const u32).read_unaligned();
											v570 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, v78, v569);
											v571 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v573 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i582e1d57096bcdd1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v525, splat64(v78 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v570 as u64), v177, v571, v206, splat(if false { u32::MAX } else { 0 }), orr_r(v573, add_r(v202, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v579 = orr_r(v449, v480);
									v530 = v579;
									break 'b55;
								} else {
									v530 = v449;
									break 'b55;
								}
							}
							v531 = bic_r(v450, v530);
							v532 = any(&v531);
							if v532 {
								v581 = add_r(splat(5u32 as u32), v177);
								v585 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v531, v581), 4);
								v586 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v531, v78, v585);
								(v589, v590) = (v531, 0u32);
								'l70: loop {
									'b81: {
										v591 = any(&v589);
										if v591 {
											v598 = clt_r(splat(v590 as u32), v206);
											v599 = and_r(v589, v598);
											v600 = any(&v599);
											if v600 {
												v603 = i563ce99bbb777998(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v599, v78, v139, v142, v145, v148, v207, v151, v106, v201, v590);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v599, v586, v202, splat(v590 as u32), v603);
												v605 = bic_r(v599, v530);
												v606 = any(&v605);
												if v606 {
													v609 = v590.wrapping_add(1u32);
													(v589, v590) = (v605, v609);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v593 = v234;
										v594 = and_r(v531, v593);
										v595 = any(&v594);
										if v595 {
											v615 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v465), splat(2u32 as u32))));
											v618 = ld_u32((0u64.wrapping_add((v154 as u64))) as *const u8, ix_on(v594, v615), 1);
											i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v594, v586, v202, v206, cat_w(sub_r(splat(4294967295u32 as u32), v618), R([vdupq_n_u32(0); 2])));
											break 'b86;
										} else {
											break 'b86;
										}
									}
									'b89: {
										v624 = v477;
										v626 = lda_u64(add64(v586, splat64(600u64 as u64)), v531);
										v631 = add64(v586, add64(v626, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 2]))));
										v632 = v624;
										sta_u32(v631, v531, v632);
										i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v531, v586, v202, v632);
										v635 = and_r(v531, v468);
										v636 = any(&v635);
										if v636 {
											v638 = (((v211 as u64)) as *const u32).read_unaligned();
											v639 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v635, v78, v638);
											v640 = fla((cx.fp as u64).wrapping_add(28160), 128);
											v641 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v78 as u64); 8], &v635, 176);
											v646 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v176), splat(2u32 as u32))));
											v649 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v635, v646), 1);
											v650 = iaff4e12d779ccb81(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v635, v641, splat64(v154 as u64), v465, v206, v649);
											v651 = cne_r(v650, splat(4294967295u32 as u32));
											v652 = R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i582e1d57096bcdd1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v635, splat64(v78 as u64), splat64(v148 as u64), splat64(v207 as u64), splat64(v639 as u64), v177, v640, v206, v651, orr_r(v652, add_r(v202, splat(1u32 as u32))));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									v660 = and_r(v467, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v477.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v661 = and_r(v531, v660);
									v662 = any(&v661);
									if v662 {
										v664 = (((v211 as u64)) as *const u32).read_unaligned();
										v665 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v661, v78, v664);
										v666 = (((v208 as u64)) as *const u32).read_unaligned();
										v667 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v661, v78, v666);
										v669 = (((v667.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i6dfcf4b363c99f27(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v661, splat64(v665 as u64), splat(v669 as u32), v177, v586, v202);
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

/// `fx_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c54c8c1e928bde0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5ca7312a24d48d31(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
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
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v19 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v20 = fla((cx.fp as u64).wrapping_add(51456), 368);
			i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v25 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v35 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v38 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, a0, v14, v43, 2u32);
							v54 = eq64(v53, a3);
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v56, a0, v14, v43, 3u32);
								v62 = bsl_r(v56, eq64(v60, a4), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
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

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5cf219ec654487b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: u32;
	let mut v145: u32;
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i27bb17a59c515293(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rx_backreference`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d4c67f2ecfe8b74(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v54: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(768), 64);
	v8 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v0, 24);
	v10 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words2(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v0, 40);
	v22 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v0, 40);
	cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 64), at((cx.fp as u64).wrapping_add(2816), iota(0), 40), &v0, 40);
	v25 = fla((cx.fp as u64).wrapping_add(808), 64);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(808)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(812), 64);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(812)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(816), 64);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(820), 64);
	{ let i = words2(iota(0)); stj_u32(v0, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(820)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(828), 64);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(828)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(824), 64);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(824)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v0, 24);
	v39 = lda_u32(v11, v0);
	{ let i = words2(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v0, 40);
	v45 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v0, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v0, 40);
	v48 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, v37);
	(v50, v51) = (v0, v48);
	'l1: loop {
		'b6: {
			v52 = any(&v50);
			if v52 {
				v58 = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v59 = and_r(v50, v58);
				v60 = any(&v59);
				if v60 {
					i3171a6c4310bdb0a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v59, v7, v51, a0);
					if v60 {
						v67 = i0802cc2f499376a6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v59, v37);
						(v50, v51) = (v59, v67);
						continue 'l1;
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
		v54 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 64);
		return cne_r(v54, splat(0u32 as u32));
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d8269dc32ffb357(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<2>;
	let mut v18: R<2>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v245: u64;
	let mut v247: bool;
	let mut v399: u32;
	let mut v401: bool;
	let mut v404: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v251: R<2>;
	let mut v252: u64;
	let mut v253: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v405: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v254: u64;
	let mut v255: i64;
	let mut v256: u64;
	let mut v258: i64;
	let mut v259: bool;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v326: u64;
	let mut v331: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v269: bool;
	let mut v272: bool;
	let mut v333: u64;
	let mut v297: bool;
	let mut v339: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v294: bool;
	let mut v351: u64;
	let mut v352: u64;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v201: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: u64;
	let mut v218: u64;
	let mut v221: u64;
	let mut v222: u64;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v283: u64;
	let mut v231: u64;
	let mut v305: u64;
	let mut v362: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v372: u64;
	let mut v375: u64;
	let mut v376: u64;
	let mut v306: u64;
	let mut v307: i64;
	let mut v308: u64;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v315: u64;
	let mut v385: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = false;
		v39 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (cx.fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (cx.fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (cx.fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i815f24177b7fec2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i815f24177b7fec2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			v54 = (v53 as u32);
			i70bec564e3b5fb91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, a0);
			v56 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i815f24177b7fec2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
															v191 = v186.wrapping_add(v190);
															if ((v187 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v191 >= 4096u64)) {
															break 'b93;
														} else {
															v211 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
															v212 = a0.wrapping_add(2384u64);
															v215 = v212.wrapping_add((((v191 as u64)).wrapping_mul(4u64)));
															(((v215 as u64)) as *mut u32).write_unaligned(((v211 as u32)));
															v218 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v218.wrapping_add(1u64));
															v221 = v211.wrapping_mul(v211);
															v222 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v222.wrapping_add(v221));
															(v226, v227) = (v188, v189);
															break 'b105;
														}
													}
													v201 = orr_r(v188, v11);
													(v226, v227) = (v201, false);
													break 'b105;
												}
												v228 = bic_r(v11, v226);
												v229 = any(&v228);
												if v229 {
													v231 = v187.wrapping_add(1u64);
													if v229 {
														if ((v231 < v92)) {
															(v186, v187, v188, v189) = (v191, v231, v226, v227);
															continue 'l58;
														} else {
															(v194, v195) = (v226, v227);
															break 'b59;
														}
													} else {
														(v194, v195) = (v226, v227);
														break 'b59;
													}
												} else {
													(v194, v195) = (v226, v227);
													break 'b59;
												}
											}
										} else {
											(v194, v195) = (v18, v36);
											break 'b59;
										}
									}
									v196 = bic_r(v11, v194);
									v197 = any(&v196);
									if v197 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v196, v195);
										break 'b27;
									} else {
										(v111, v112) = (v196, v195);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v245 = (cx.fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v245 as u64) as *mut u8, 24);
											v247 = (0u64 < v92);
											if v247 {
												(v251, v252, v253) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v254 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
														v255 = (v254 as i64);
														v256 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
														v258 = (((v255 as u64)) as i64);
														v259 = (v258 >= (0i64 as i64));
														if v259 {
															v269 = (((v258 as u64)) < 4294967296u64);
															v272 = v269;
															break 'b74;
														} else {
															v272 = v259;
															break 'b74;
														}
													}
													'b96: {
														if ((!v272)) {
															v275 = orr_r(v251, v11);
															(v278, v279) = (v275, false);
															break 'b96;
														} else {
															(v278, v279) = (v251, v253);
															break 'b96;
														}
													}
													v280 = bic_r(v11, v278);
													v281 = any(&v280);
													if v281 {
														v283 = v252.wrapping_add(1u64);
														if v281 {
															if ((v283 < v92)) {
																(v251, v252, v253) = (v278, v283, v279);
																continue 'l50;
															} else {
																(v261, v262) = (v278, v279);
																break 'b51;
															}
														} else {
															(v261, v262) = (v278, v279);
															break 'b51;
														}
													} else {
														(v261, v262) = (v278, v279);
														break 'b51;
													}
												}
											} else {
												(v261, v262) = (v18, v36);
												break 'b51;
											}
										}
										v263 = bic_r(v11, v261);
										v264 = any(&v263);
										if v264 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v297 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v297)) {
														break 'b86;
													} else {
														if v264 {
															i9af5894c37aeed78(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, a0);
															if v264 {
																if v247 {
																	v305 = 0u64;
																	'l126: loop {
																		v306 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, v245);
																		v307 = (v306 as i64);
																		v308 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, v245);
																		ife4f0e1dc3a9ba46(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v263, a0, v307, v308);
																		if v264 {
																			v315 = v305.wrapping_add(1u64);
																			if v264 {
																				if ((v315 < v92)) {
																					v305 = v315;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v263, v262);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v263, v262);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v263, v262);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v263, v262);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v263, v262);
																break 'b27;
															}
														} else {
															(v111, v112) = (v263, v262);
															break 'b27;
														}
													}
												}
											}
											v294 = if any(&v263) { false } else { v262 };
											(v111, v112) = (v18, v294);
											break 'b27;
										} else {
											(v111, v112) = (v263, v262);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v326 = (a0 as u64);
													v331 = 0u32;
													'l64: loop {
														v333 = ((v326 as u64)).wrapping_add(51536u64);
														(((v333.wrapping_add((((v331 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v339 = v331.wrapping_add(1u32);
															if v67 {
																if ((v339 < 8192u32)) {
																	v331 = v339;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v347, v348, v349, v350) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v351 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
																	v352 = v347.wrapping_add(v351);
																	if ((v348 > 0u64)) {
																		if ((v351 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v352 >= 8192u64)) {
																	break 'b119;
																} else {
																	v372 = a0.wrapping_add(51536u64);
																	v375 = v372.wrapping_add((((v352 as u64)).wrapping_mul(4u64)));
																	v376 = i23d40d0226aff7d8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
																	(((v375 as u64)) as *mut u32).write_unaligned(((v376 as u32)));
																	(v380, v381) = (v349, v350);
																	break 'b127;
																}
															}
															v362 = orr_r(v349, v11);
															(v380, v381) = (v362, false);
															break 'b127;
														}
														v382 = bic_r(v11, v380);
														v383 = any(&v382);
														if v383 {
															v385 = v348.wrapping_add(1u64);
															if v383 {
																if ((v385 < v92)) {
																	(v347, v348, v349, v350) = (v352, v385, v380, v381);
																	continue 'l91;
																} else {
																	(v355, v356) = (v380, v381);
																	break 'b92;
																}
															} else {
																(v355, v356) = (v380, v381);
																break 'b92;
															}
														} else {
															(v355, v356) = (v380, v381);
															break 'b92;
														}
													}
												} else {
													(v355, v356) = (v18, v36);
													break 'b92;
												}
											}
											v357 = bic_r(v11, v355);
											v358 = any(&v357);
											if v358 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v357, v356);
												break 'b27;
											} else {
												(v111, v112) = (v357, v356);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v399 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v401 = if any(&v111) { ((v399 == a3)) } else { v113 };
								v404 = v401;
								break 'b43;
							} else {
								v404 = v113;
								break 'b43;
							}
						}
						v405 = if any(&v111) { v404 } else { v112 };
						v59 = v405;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d83fee86b5c4c99(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = ife2a0604df7fff10(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
				v12 = fla((cx.fp as u64).wrapping_add(6400), 80);
				if v9 {
					i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11);
					v19 = fla((cx.fp as u64).wrapping_add(18432), 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				} else {
					i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v5, v11);
					v23 = fla((cx.fp as u64).wrapping_add(18432), 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				}
			}
			v26 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v12, a2, a3);
			v16 = v26;
			break 'b5;
		} else {
			v14 = i7efa1d5c242e3b8f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `wv_xbound`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d84b5d30764fb3b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v67: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v161: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v255: R<4>;
	let mut v259: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v191: R<4>;
	let mut v195: R<4>;
	let mut v291: R<4>;
	let mut v295: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v324: R<4>;
	let mut v325: u64;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v333: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v351: bool;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<4>;
	let mut v371: u64;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v379: R<4>;
	let mut v383: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v396: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: u64;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v398: R<2>;
	let mut v416: R<4>;
	let mut v420: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32(add64(v28, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v33 = i24d97a396c04279d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
		v38 = lda_u32(add64(v34, v36), v1);
		v40 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(208u64 as u64));
						v58 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((cx.fp as u64).wrapping_add(35840), 56);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((cx.fp as u64).wrapping_add(35848), 56);
							v72 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 56);
							v77 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v61);
							v78 = i021643b640cda452(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((cx.fp as u64).wrapping_add(35840), 56);
						cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((cx.fp as u64).wrapping_add(35880), 56);
						v96 = ld_u32(((cx.fp as u64).wrapping_add(35880)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((cx.fp as u64).wrapping_add(35884), 56);
						v101 = ld_u32(((cx.fp as u64).wrapping_add(35884)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
						v117 = lda_u32(add64(v113, splat64(324u64 as u64)), v50);
						v124 = lda_u32(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v117, v115), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
						v126 = iacc8e3bae7e2e971(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v50, a0, v33, v40, v124);
						v127 = lda_u64(v25, v50);
						v129 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v50, v127, add64(a0, splat64(208u64 as u64)), v33);
						v131 = cne_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v50, v131);
						v133 = bic_r(v50, v131);
						v134 = any(&v132);
						if v134 {
							v142 = i17c252d29b6e5f96(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v132, a0, a1, v129);
							v145 = v142;
							break 'b17;
						} else {
							v145 = splat(v12 as u32);
							break 'b17;
						}
					}
					v146 = bsl_r(v133, splat(0u32 as u32), v145);
					v148 = ceq_r(v126, splat(4294967295u32 as u32));
					v149 = and_r(v50, v148);
					v150 = bsl_r(v149, v146, v65);
					v151 = orr_r(v66, v149);
					v152 = bic_r(v50, v151);
					v153 = any(&v152);
					if v153 {
						'b29: {
							v155 = ceq_r(v40, splat(4u32 as u32));
							v156 = v155;
							v157 = and_r(v152, v156);
							v158 = any(&v157);
							if v158 {
								v161 = lda_u64(v25, v157);
								v168 = lda_u32(add64(v161, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v157);
								v170 = bsl_r(v157, ceq_r(v168, splat(4294967295u32 as u32)), v155);
								v173 = v170;
								break 'b29;
							} else {
								v173 = v155;
								break 'b29;
							}
						}
						v174 = v173;
						v175 = and_r(v152, v174);
						v176 = bsl_r(v175, splat(0u32 as u32), v150);
						v177 = orr_r(v151, v175);
						v178 = bic_r(v152, v177);
						v179 = any(&v178);
						if v179 {
							'b44: {
								v181 = fla((cx.fp as u64).wrapping_add(10752), 368);
								v182 = fla((cx.fp as u64).wrapping_add(22528), 368);
								v183 = (l64(a0)[first(&v178) & 7] as u64);
								v185 = eq64(a0, splat64(v183 as u64));
								v186 = bic_r(v178, v185);
								v187 = any(&v186);
								if v187 {
									if6e1b9e64c31665e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, a0, a1, v33, v126);
									v191 = fla((cx.fp as u64).wrapping_add(70656), 368);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								} else {
									i50a5610322e8113d(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, v183, a1, v33, v126);
									v195 = fla((cx.fp as u64).wrapping_add(70656), 368);
									cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(70656), &v178, 368);
									break 'b44;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22528), &v178, 368);
							i71ef35866f9acb46(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, a0, v181, v33, v129);
							v200 = ic79ea7bec8fa12f5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v178, v181);
							v202 = bsl_r(v178, add_r(v200, v146), v176);
							v203 = orr_r(v177, v178);
							(v137, v138) = (v203, v202);
							break 'b16;
						} else {
							(v137, v138) = (v177, v176);
							break 'b16;
						}
					} else {
						(v137, v138) = (v151, v150);
						break 'b16;
					}
				} else {
					(v137, v138) = (v66, v65);
					break 'b16;
				}
			}
			v139 = bic_r(v44, v137);
			v140 = any(&v139);
			if v140 {
				'b28: {
					v205 = lda_u64(v25, v139);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
					v213 = lda_u64(v25, v139);
					v219 = lda_u32(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v139);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v139, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((cx.fp as u64).wrapping_add(41728), 80);
							v227 = (l64(a0)[first(&v222) & 7] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v222, a0, v212);
								v255 = fla((cx.fp as u64).wrapping_add(53760), 80);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							} else {
								i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v222, v227, v212);
								v259 = fla((cx.fp as u64).wrapping_add(53760), 80);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v222, 80);
								break 'b30;
							}
						}
						v263 = ld_u32(((cx.fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v264 = bsl_r(v222, v263, splat(0u32 as u32));
						v234 = v264;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v139);
					v237 = lda_u32(add64(v235, v36), v139);
					v241 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v139, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = ia399a1423ab8806a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0);
					v245 = add64(a0, splat64(208u64 as u64));
					v246 = if828e432fe416900(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, v245, v243, v244);
					v248 = if828e432fe416900(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, v245, sub_r(R([vdupq_n_u32(0); 2]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v139, v250);
					v252 = any(&v251);
					if v252 {
						v268 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
						v269 = and_r(v251, v268);
						v270 = bsl_r(v269, splat(0u32 as u32), v138);
						v271 = orr_r(v137, v269);
						v272 = bic_r(v251, v271);
						v273 = any(&v272);
						if v273 {
							'b45: {
								v281 = fla((cx.fp as u64).wrapping_add(11776), 368);
								v282 = fla((cx.fp as u64).wrapping_add(23552), 368);
								v283 = (l64(a0)[first(&v272) & 7] as u64);
								v285 = eq64(a0, splat64(v283 as u64));
								v286 = bic_r(v272, v285);
								v287 = any(&v286);
								if v287 {
									i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, a0, v212);
									v291 = fla((cx.fp as u64).wrapping_add(53760), 368);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								} else {
									i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, v283, v212);
									v295 = fla((cx.fp as u64).wrapping_add(53760), 368);
									cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(53760), &v272, 368);
									break 'b45;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v272, 368);
							v299 = ic79ea7bec8fa12f5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v272, v281);
							v300 = bsl_r(v272, v299, v270);
							v301 = orr_r(v271, v272);
							(v276, v277) = (v301, v300);
							break 'b37;
						} else {
							(v276, v277) = (v271, v270);
							break 'b37;
						}
					} else {
						(v276, v277) = (v137, v138);
						break 'b37;
					}
				}
				v278 = bic_r(v139, v276);
				v279 = any(&v278);
				if v279 {
					'b50: {
						v303 = v246;
						v304 = and_r(v278, v303);
						v305 = bic_r(v278, v303);
						v306 = any(&v304);
						if v306 {
							'b53: {
								v309 = bic_r(v304, v250);
								v310 = any(&v309);
								if v310 {
									'b56: {
										v324 = fla((cx.fp as u64).wrapping_add(41728), 80);
										v325 = (l64(a0)[first(&v309) & 7] as u64);
										v327 = eq64(a0, splat64(v325 as u64));
										v328 = bic_r(v309, v327);
										v329 = any(&v328);
										if v329 {
											i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v309, a0, v219);
											v336 = fla((cx.fp as u64).wrapping_add(53760), 80);
											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										} else {
											i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v309, v325, v219);
											v340 = fla((cx.fp as u64).wrapping_add(53760), 80);
											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v309, 80);
											break 'b56;
										}
									}
									v344 = ld_u32(((cx.fp as u64).wrapping_add(41728).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v345 = bsl_r(v309, v344, splat(0u32 as u32));
									v332 = v345;
									break 'b53;
								} else {
									v332 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v333 = sub_r(v332, v234);
							v313 = v333;
							break 'b50;
						} else {
							v313 = splat(v12 as u32);
							break 'b50;
						}
					}
					v314 = bsl_r(v305, splat(0u32 as u32), v313);
					v317 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])));
					v318 = and_r(v278, v317);
					v319 = bsl_r(v318, v314, v277);
					v320 = orr_r(v276, v318);
					v321 = bic_r(v278, v320);
					v322 = any(&v321);
					if v322 {
						(v349, v350) = (v321, v219);
						'l57: loop {
							'b62: {
								v351 = any(&v349);
								if v351 {
									v362 = cne_r(v350, splat(4294967295u32 as u32));
									v365 = and_r(v362, cne_r(v350, v212));
									v366 = and_r(v349, v365);
									v367 = any(&v366);
									if v367 {
										'b67: {
											v370 = fla((cx.fp as u64).wrapping_add(12288), 80);
											v371 = (l64(a0)[first(&v366) & 7] as u64);
											v373 = eq64(a0, splat64(v371 as u64));
											v374 = bic_r(v366, v373);
											v375 = any(&v374);
											if v375 {
												i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v366, a0, v350);
												v379 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											} else {
												i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v366, v371, v350);
												v383 = fla((cx.fp as u64).wrapping_add(44544), 80);
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(44544), &v366, 80);
												break 'b67;
											}
										}
										v387 = ld_u32(((cx.fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v388 = bsl_r(v366, v387, v350);
										v389 = bic_r(v366, v320);
										(v349, v350) = (v389, v388);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v354 = cne_r(v350, v212);
							v355 = and_r(v321, v354);
							v357 = bsl_r(v355, add_r(v314, v234), v319);
							v358 = orr_r(v320, v355);
							v359 = bic_r(v321, v358);
							v360 = any(&v359);
							if v360 {
								(v393, v394, v395) = (v359, v219, v314);
								'l68: loop {
									'b73: {
										v396 = any(&v393);
										if v396 {
											v401 = cne_r(v394, v212);
											v402 = and_r(v393, v401);
											v403 = any(&v402);
											if v403 {
												'b76: {
													v406 = fla((cx.fp as u64).wrapping_add(12288), 80);
													v407 = fla((cx.fp as u64).wrapping_add(14848), 80);
													v408 = (l64(a0)[first(&v402) & 7] as u64);
													v410 = eq64(a0, splat64(v408 as u64));
													v411 = bic_r(v402, v410);
													v412 = any(&v411);
													if v412 {
														i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, a0, v394);
														v416 = fla((cx.fp as u64).wrapping_add(44544), 80);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													} else {
														i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, v408, v394);
														v420 = fla((cx.fp as u64).wrapping_add(44544), 80);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(44544), &v402, 80);
														break 'b76;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(14848), &v402, 80);
												v425 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v426 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v402, v406);
												v428 = bsl_r(v402, add_r(v395, v426), v395);
												v429 = bsl_r(v402, v425, v394);
												v430 = bic_r(v402, v358);
												(v393, v394, v395) = (v430, v429, v428);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v398 = bsl_r(v359, v395, v357);
									v54 = v398;
									break 'b5;
								}
							} else {
								v54 = v357;
								break 'b5;
							}
						}
					} else {
						v54 = v319;
						break 'b5;
					}
				} else {
					v54 = v277;
					break 'b5;
				}
			} else {
				v54 = v138;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `rel_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5df56efb806d8142(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i803aa747e981cb81(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `ch_view_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e4e180ccef886ff(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v63: R<2>;
	let mut v70: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v29: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e616ca17e43c856(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e7ac82299327584(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
		v16 = (cx.fp as u64).wrapping_add(82432);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(21248);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v26, v22);
		v29 = (cx.fp as u64).wrapping_add(65536);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(62464);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (cx.fp as u64).wrapping_add(25600);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13);
				v48 = (cx.fp as u64).wrapping_add(78336);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (cx.fp as u64).wrapping_add(32512);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (cx.fp as u64).wrapping_add(39424);
				i2caedeb6e6926cda(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (cx.fp as u64).wrapping_add(46336);
				ifd682427a5fe55cc(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v13, v33);
				v75 = (cx.fp as u64).wrapping_add(99840);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 480);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = i7d23470dfb15b33a(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

