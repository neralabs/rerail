//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe fn ibb740de6333925f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i9d74d8394ecb5c5f(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_get`, called.
pub(super) unsafe fn ibbe1412c9e003b5d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: i64;
	let mut v33: i64;
	let mut v30: u64;
	let mut v31: i64;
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
			v27 = id52cc3b0065b2fd2(cx, fp.wrapping_add(8704), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i2c918170914284a3(cx, fp.wrapping_add(10240), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `delta_start`, called.
pub(super) unsafe fn ibbed7e29c03ca13e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	v6 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 2]);
	v15 = false;
	(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v10 as u32), v11, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v17);
			if v26 {
				v32 = cne_r(v18, splat(4294967295u32 as u32));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ied4ec9dab9b0fd4b(cx, fp.wrapping_add(7168), v33, a0, v18);
						v39 = lda_u32(add64(v37, splat64(328u64 as u64)), v33);
						v41 = bsl_r(v33, ceq_r(v39, splat(810440018u32 as u32)), v19);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v48 = i3c32411dbf23d8d4(cx, fp.wrapping_add(7168), v44, v37);
							v50 = bsl_r(v44, add_r(v20, v48), v21);
							v51 = orr_r(v22, v44);
							(v54, v55) = (v51, v50);
							break 'b9;
						} else {
							(v54, v55) = (v22, v21);
							break 'b9;
						}
					}
					v56 = bic_r(v33, v54);
					v57 = any(&v56);
					if v57 {
						v60 = lda_u32(add64(v37, splat64(336u64 as u64)), v56);
						v62 = lda_u32(add64(v37, splat64(332u64 as u64)), v56);
						v64 = clt_r(v60, v62);
						v65 = and_r(v56, v64);
						v66 = bic_r(v56, v64);
						v68 = bsl_r(v66, v62, bsl_r(v65, v60, v23));
						v69 = bsl_r(v56, v68, v24);
						v71 = bsl_r(v56, add_r(v20, v69), v20);
						v73 = lda_u32(add64(v37, splat64(64u64 as u64)), v56);
						v74 = ceq_r(v73, splat(809911634u32 as u32));
						v75 = v74;
						v76 = and_r(v56, v75);
						v78 = lda_u32(add64(v37, splat64(68u64 as u64)), v76);
						v81 = and_r(v74, cgt_r(v78, splat(0u32 as u32)));
						v82 = and_r(v56, v81);
						v83 = bic_r(v56, v81);
						v85 = lda_u32(add64(v37, splat64(72u64 as u64)), v82);
						v87 = bsl_r(v83, splat(4294967295u32 as u32), bsl_r(v82, v85, v25));
						v88 = bsl_r(v56, v87, v18);
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v88, v41, v71, v55, v54, v68, v69, v87);
						continue 'l1;
					} else {
						(v17, v18, v19, v20, v21, v22, v23, v24, v25) = (v56, v18, v41, v20, v55, v54, v23, v24, v25);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = bic_r(v6, v22);
		return bsl_r(v28, v20, v21);
	}
}

/// `own_get`, called.
pub(super) unsafe fn ibc650833c93dbb42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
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
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i3c6e6abc4dfee962(cx, fp.wrapping_add(8704), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i8c365a8290b212fb(cx, fp.wrapping_add(10240), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `claim`, called.
pub(super) unsafe fn ibc94286dc9a0c651(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 2]));
			v30 = i97c246ae9919994e(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 2]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `wave_head_count_inner`, called.
pub(super) unsafe fn ibca4bcd2085ac94d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v136: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v196: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v210: R<2>;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(25600), v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i8cf16ad617cd3884(cx, fp.wrapping_add(25600), v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i17089158143bacd6(cx, fp.wrapping_add(25600), v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = v88.wrapping_add(360u64);
			v90 = (((v89 as u64)) as *const u32).read_unaligned();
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
			v111 = and_r(v11, v110);
			v112 = bic_r(v11, v111);
			v113 = any(&v112);
			if v113 {
				'b12: {
					v116 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v117 = ifa2d98e645295ed8(cx, fp.wrapping_add(25600), v112, v63, v116);
					v119 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v120 = ifa2d98e645295ed8(cx, fp.wrapping_add(25600), v112, v63, v119);
					v122 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v123 = ifa2d98e645295ed8(cx, fp.wrapping_add(25600), v112, v63, v122);
					v125 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v126 = ifa2d98e645295ed8(cx, fp.wrapping_add(25600), v112, v63, v125);
					v128 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v80 as u64)) as *const u32).read_unaligned();
					v130 = i38891fc5f99df68f(cx, fp.wrapping_add(25600), v112, v123, v126, v117, v103, v129, v128);
					v131 = v117.wrapping_add(324u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v136 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v132 as u32), v103), splat(3u32 as u32))));
					v138 = add64(splat64(v117 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
					v139 = cne_r(v130, splat(4294967295u32 as u32));
					v141 = and_r(v139, cne_r(v130, splat(4294967294u32 as u32)));
					v143 = and_r(v141, cne_r(v130, splat(4294967293u32 as u32)));
					v146 = and_r(v143, cne_r(v130, splat(4294967292u32 as u32)));
					v147 = bic_r(v112, v146);
					stg_u32_o((0u64.wrapping_add((v117 as u64))) as *mut u8, v136, 1, v112, bsl_r(v147, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v151 = ceq_r(v130, splat(4294967294u32 as u32));
					v152 = and_r(v112, v151);
					v153 = bic_r(v112, v151);
					v154 = any(&v152);
					if v154 {
						v157 = (fp as u64).wrapping_add(21504);
						v159 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v160 = ifa2d98e645295ed8(cx, fp.wrapping_add(25600), v152, v63, v159);
						v161 = (fp as u64).wrapping_add(23040);
						i2f68cede23da0c0f(cx, fp.wrapping_add(25600), v152, v77, v120, v160, 5u32, v128, 2u32);
						v163 = (fp as u64).wrapping_add(28672);
						core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 48);
						core::ptr::copy((v161 as u64) as *const u8, (v157 as u64) as *mut u8, 48);
						v166 = v120.wrapping_add(448u64);
						v167 = (((v131 as u64)) as *const u32).read_unaligned();
						v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v103), splat(1u32 as u32))));
						v174 = ldg_u32_o((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v152, v171), 1);
						v177 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32)));
						v179 = add64(splat64(v166 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
						v180 = i0c2b7797b66c4ec6(cx, fp.wrapping_add(25600), v152, v63, v123, v126, v157, v117, v103);
						{ let a = at(0u64.wrapping_add((v166 as u64)), v177, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v180)))); let ys = [0; 8]; let b = bits(&v152); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v186 = any(&v153);
				if v186 {
					'b17: {
						v189 = ceq_r(v130, splat(4294967293u32 as u32));
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							{ let a = [(v120.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v190); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							(((v89 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v201 = any(&v191);
					if v201 {
						v204 = ceq_r(v130, splat(4294967292u32 as u32));
						v205 = and_r(v191, v204);
						v206 = any(&v205);
						if v206 {
							{ let a = [(v120.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v205); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							(((v89 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `wave_filter_write_inner`, called.
pub(super) unsafe fn ibcf535d7fd2849dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(25088), v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i8cf16ad617cd3884(cx, fp.wrapping_add(25088), v10, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i17089158143bacd6(cx, fp.wrapping_add(25088), v10, a5, a3, v65);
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
			v97 = (fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v10, v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v10, v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (fp as u64).wrapping_add(21248);
			i2f68cede23da0c0f(cx, fp.wrapping_add(25088), v10, v73, v100, v103, 8u32, v105, v107);
			v110 = (fp as u64).wrapping_add(28160);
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
				v129 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v124, v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v124, v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v148, v59, v153);
					v155 = id33531ac4315f56c(cx, fp.wrapping_add(25088), v148, v129, v154, v132, v115, v142, 5u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = i5b9d141c45697e35(cx, fp.wrapping_add(25088), v160, v129, v132, v115, v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v166, v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v166, v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v166, v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v166, v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v166, v59, v182);
								v185 = i1a7f6ffeac01c3c0(cx, fp.wrapping_add(25088), v166, v59, v129, v173, v176, v178, v180, v97, v132, v115, v155, 5u32, v183, and_r(v141, splat(268435455u32 as u32)));
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v167, v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v167, v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v167, v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v167, v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = ifa2d98e645295ed8(cx, fp.wrapping_add(25088), v167, v59, v201);
							v204 = i1a7f6ffeac01c3c0(cx, fp.wrapping_add(25088), v167, v59, v129, v192, v195, v197, v199, v97, v132, v115, v155, 5u32, v202, and_r(v141, splat(268435455u32 as u32)));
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

/// `k0_pass_stmts_inner`, called.
pub(super) unsafe fn ibd08c41b80177be4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v10: R<2>;
	let mut v42: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v224: bool;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v250: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v265: u32;
	v10 = k;
	v42 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	ie93a7da91bb09a58(cx, fp.wrapping_add(35328), v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i8cf16ad617cd3884(cx, fp.wrapping_add(35328), v10, a5, a3, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i17089158143bacd6(cx, fp.wrapping_add(35328), v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ifa2d98e645295ed8(cx, fp.wrapping_add(35328), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = ifa2d98e645295ed8(cx, fp.wrapping_add(41984), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = ifa2d98e645295ed8(cx, fp.wrapping_add(35328), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 400u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = if86b6e5344ce61c6(cx, fp.wrapping_add(35328), v10, v83, 2u32, ((v148.wrapping_add(40u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 168);
				v175 = fla((fp as u64).wrapping_add(27904), 168);
				icf1375e83ee14938(cx, fp.wrapping_add(35328), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(47104), 168);
				cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(47104), &v10, 168);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(27904), &v10, 168);
				v180 = i88dcefeb6595190b(cx, fp.wrapping_add(35328), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194, v195, v196, v197, v198, v199) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v173 as u32), splat(v42 as u32), splat(v42 as u32));
					'l29: loop {
						'b34: {
							v200 = add_r(splat(v193 as u32), a30);
							v201 = clt_r(v200, splat(v180 as u32));
							v202 = v201;
							v203 = and_r(v10, v202);
							v204 = any(&v203);
							if v204 {
								v208 = i91286dcfe18a8118(cx, fp.wrapping_add(35328), v203, v174, v200);
								v209 = bsl_r(v203, v208, v201);
								v212 = v209;
								break 'b34;
							} else {
								v212 = v201;
								break 'b34;
							}
						}
						'b37: {
							v213 = fla((fp as u64).wrapping_add(34304), 8);
							v214 = v212;
							v215 = and_r(v10, v214);
							v216 = bic_r(v10, v214);
							v218 = bsl_r(v216, splat(0u32 as u32), bsl_r(v215, splat(1u32 as u32), v194));
							v219 = fla((fp as u64).wrapping_add(34560), 8);
							i49ba7e3903bffb0c(cx, fp.wrapping_add(35328), v10, v218, a30, a31, a27);
							v221 = fla((fp as u64).wrapping_add(38400), 8);
							cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(38400), &v10, 8);
							cpyb((fp as u64).wrapping_add(34304), (fp as u64).wrapping_add(34560), &v10, 8);
							v224 = any(&v215);
							if v224 {
								v226 = bsl_r(v215, splat(v148 as u32), v195);
								v227 = (((v144 as u64)) as *const u32).read_unaligned();
								v228 = bsl_r(v215, splat(v227 as u32), v196);
								v230 = add_r(v226, mul_r(splat(32u32 as u32), v228));
								v231 = ld_u32(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v236 = add_r(v230, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v231)), splat(0u32 as u32))));
								{ let i = words2(v236); stj_u32(v215, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v240 = bsl_r(v215, splat(v148 as u32), v198);
								v241 = (((v144 as u64)) as *const u32).read_unaligned();
								v242 = bsl_r(v215, splat(v241 as u32), v199);
								v244 = add_r(v240, mul_r(splat(32u32 as u32), v242));
								v245 = ld_u32(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
								v250 = add_r(v244, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v197, v245)), splat(1u32 as u32))));
								{ let i = words2(v250); stj_u32(v215, v200, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v256, v257, v258, v259) = (v226, v228, v240, v242);
								break 'b37;
							} else {
								(v256, v257, v258, v259) = (v195, v196, v198, v199);
								break 'b37;
							}
						}
						v260 = fla((fp as u64).wrapping_add(34308), 8);
						v261 = ld_u32(((fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
						v262 = add_r(v197, v261);
						v263 = any(&v10);
						if v263 {
							v265 = v193.wrapping_add(a31);
							if v263 {
								if ((v265 < v180)) {
									(v193, v194, v195, v196, v197, v198, v199) = (v265, v218, v256, v257, v262, v258, v259);
									continue 'l29;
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
}

/// `merge_rowsout_items`'s chunk of every lane.
pub(super) unsafe fn ibd41c1662a410d65(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1271fe0bbf39d1c5(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_adds`, called.
pub(super) unsafe fn ibd53ffa42554c017(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v107: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<4>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v102: u32;
	let mut v109: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v94: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v196: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v157: i64;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v185: u32;
	let mut v221: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v177: u32;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v269: R<4>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v291: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v283: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b23: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b23;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b23;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b15: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				'b22: {
					if v34 {
						if ((0u32 < a3)) {
							(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
							'l24: loop {
								'b36: {
									v116 = (((base_on(&v109, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v122 = (((base_on(&v109, (a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v123 = bsl_r(v109, splat(v122 as u32), v111);
									v124 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v123.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v125 = any(&v109);
									if v125 {
										(v137, v138, v139, v140) = (v109, v124, 0u32, v112);
										'l35: loop {
											'b46: {
												v141 = v138;
												v142 = and_r(v137, v141);
												v143 = any(&v142);
												if v143 {
													v157 = i2d5fcda90007b2c1(cx, fp.wrapping_add(30720), v142, a2, v110, v139);
													v159 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v160 = 8u32.wrapping_mul(v139);
													v161 = add_r(v159, splat(v160 as u32));
													v164 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v142, v161), 1);
													v166 = bsl_w(v142, v164, v140);
													v168 = bsl_r(v142, eq64(splat64(v157 as u64), v166), v138);
													(v171, v172) = (v168, v166);
													break 'b46;
												} else {
													(v171, v172) = (v138, v140);
													break 'b46;
												}
											}
											v173 = bsl_r(v137, v171, v138);
											v174 = bic_r(v137, v113);
											v175 = any(&v174);
											if v175 {
												v177 = v139.wrapping_add(1u32);
												if v175 {
													if ((v177 < 4u32)) {
														(v137, v138, v139, v140) = (v174, v173, v177, v172);
														continue 'l35;
													} else {
														(v145, v146) = (v173, v172);
														break 'b36;
													}
												} else {
													(v145, v146) = (v173, v172);
													break 'b36;
												}
											} else {
												(v145, v146) = (v173, v172);
												break 'b36;
											}
										}
									} else {
										(v145, v146) = (v124, v112);
										break 'b36;
									}
								}
								v147 = bic_r(v109, v113);
								v148 = v145;
								v149 = and_r(v147, v148);
								v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v114);
								v151 = orr_r(v113, v149);
								v152 = bic_r(v109, v151);
								v153 = any(&v152);
								if v153 {
									v185 = v110.wrapping_add(1u32);
									if v153 {
										if ((v185 < a3)) {
											(v109, v110, v111, v112, v113, v114) = (v152, v185, v123, v146, v151, v150);
											continue 'l24;
										} else {
											(v127, v128) = (v151, v150);
											break 'b22;
										}
									} else {
										(v127, v128) = (v151, v150);
										break 'b22;
									}
								} else {
									(v127, v128) = (v151, v150);
									break 'b22;
								}
							}
						} else {
							(v127, v128) = (v31, v32);
							break 'b22;
						}
					} else {
						(v127, v128) = (v31, v32);
						break 'b22;
					}
				}
				v129 = bic_r(v33, v127);
				v130 = any(&v129);
				if v130 {
					if ((a4 == 4294967295u32)) {
						v196 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v128);
						v107 = v196;
						break 'b15;
					} else {
						if v130 {
							v199 = fla((fp as u64).wrapping_add(6912), 352);
							v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v202 = add_r(v201, splat(0u32 as u32));
							v205 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v202), 1);
							v206 = v205;
							v207 = fla((fp as u64).wrapping_add(18176), 352);
							i02425879987282d5(cx, fp.wrapping_add(30720), v129, a0, a4, 0u32, v206);
							v209 = fla((fp as u64).wrapping_add(59904), 352);
							cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(59904), &v129, 352);
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(18176), &v129, 352);
							v212 = iacfe418d8ab7bde1(cx, fp.wrapping_add(30720), v129, v199);
							(v215, v216, v217, v218, v219, v220) = (v129, v212, splat64(v19 as u64), splat64(v19 as u64), v127, v128);
							'l45: loop {
								'b57: {
									v221 = any(&v215);
									if v221 {
										v229 = cne_r(v216, splat(4294967295u32 as u32));
										v230 = and_r(v215, v229);
										v231 = any(&v230);
										if v231 {
											'b65: {
												if v231 {
													(v236, v237, v238, v239, v240) = (v230, splat(if true { u32::MAX } else { 0 }), 1u32, v217, v218);
													'l64: loop {
														'b70: {
															v241 = v237;
															v242 = and_r(v236, v241);
															v243 = any(&v242);
															if v243 {
																v258 = i97cd309cdef6c779(cx, fp.wrapping_add(40448), v242, a0, a4, v216);
																v259 = fla((fp as u64).wrapping_add(37120), 80);
																ie62daab242077964(cx, fp.wrapping_add(40448), v242, a0, v258);
																v261 = fla((fp as u64).wrapping_add(49152), 80);
																cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(49152), &v242, 80);
																v263 = i895ddc96e08d92c1(cx, fp.wrapping_add(40448), v242, v259, v216, splat(v238 as u32));
																v264 = bsl_w(v242, v263, v239);
																v265 = 8u32.wrapping_mul(v238);
																v266 = add_r(v201, splat(v265 as u32));
																v269 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v266), 1);
																v271 = bsl_w(v242, v269, v240);
																v273 = bsl_r(v242, eq64(v264, v271), v237);
																(v276, v277, v278) = (v273, v264, v271);
																break 'b70;
															} else {
																(v276, v277, v278) = (v237, v239, v240);
																break 'b70;
															}
														}
														v279 = bsl_r(v236, v276, v237);
														v280 = bic_r(v236, v219);
														v281 = any(&v280);
														if v281 {
															v283 = v238.wrapping_add(1u32);
															if v281 {
																if ((v283 < 4u32)) {
																	(v236, v237, v238, v239, v240) = (v280, v279, v283, v277, v278);
																	continue 'l64;
																} else {
																	(v245, v246, v247) = (v279, v277, v278);
																	break 'b65;
																}
															} else {
																(v245, v246, v247) = (v279, v277, v278);
																break 'b65;
															}
														} else {
															(v245, v246, v247) = (v279, v277, v278);
															break 'b65;
														}
													}
												} else {
													(v245, v246, v247) = (splat(if true { u32::MAX } else { 0 }), v217, v218);
													break 'b65;
												}
											}
											v248 = bic_r(v230, v219);
											v249 = v245;
											v250 = and_r(v248, v249);
											v251 = bsl_r(v250, splat(if false { u32::MAX } else { 0 }), v220);
											v252 = orr_r(v219, v250);
											v253 = bic_r(v230, v252);
											v254 = any(&v253);
											if v254 {
												v291 = iacfe418d8ab7bde1(cx, fp.wrapping_add(30720), v253, v199);
												(v215, v216, v217, v218, v219, v220) = (v253, v291, v246, v247, v252, v251);
												continue 'l45;
											} else {
												(v223, v224) = (v252, v251);
												break 'b57;
											}
										} else {
											(v223, v224) = (v219, v220);
											break 'b57;
										}
									} else {
										(v223, v224) = (v219, v220);
										break 'b57;
									}
								}
								v225 = bic_r(v129, v223);
								v226 = bsl_r(v225, splat(if true { u32::MAX } else { 0 }), v224);
								v107 = v226;
								break 'b15;
							}
						} else {
							v107 = v128;
							break 'b15;
						}
					}
				} else {
					v107 = v128;
					break 'b15;
				}
			} else {
				v107 = v32;
				break 'b15;
			}
		}
		return v107;
	}
}

/// `state_owner`, called.
pub(super) unsafe fn ibd64c1194e7f316c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 2]);
	(v11, v12, v13, v14, v15, v16, v17, v18) = (v0, a1, splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v11);
			if v19 {
				v25 = cne_r(v12, splat(4294967295u32 as u32));
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = fla((fp as u64).wrapping_add(8960), 80);
					i04505a753b97a641(cx, fp.wrapping_add(12288), v26, splat64(a0 as u64), v12);
					v32 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v26, 80);
					v35 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v26, v35, v13);
					v41 = bsl_r(v26, v37, v14);
					v42 = bsl_r(v26, v39, v15);
					v44 = cge_r(splat(a2 as u32), v40);
					v45 = and_r(v26, v44);
					v47 = clt_r(splat(a2 as u32), v41);
					v48 = and_r(v45, v47);
					v49 = bic_r(v45, v47);
					v51 = bsl_r(v49, splat(4294967295u32 as u32), bsl_r(v48, v12, v16));
					v52 = bsl_r(v45, v51, v17);
					v53 = orr_r(v18, v45);
					v54 = bic_r(v26, v53);
					v55 = bsl_r(v54, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17, v18) = (v54, v55, v40, v41, v42, v51, v52, v53);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v0, v18);
		return bsl_r(v21, splat(4294967295u32 as u32), v17);
	}
}

/// `house_header_inner`, called.
pub(super) unsafe fn ibd75c93d9b73f61b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: u32;
	let mut v143: u64;
	let mut v147: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v287: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = i8cf16ad617cd3884(cx, fp.wrapping_add(20480), v36, a5, a3, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = i17089158143bacd6(cx, fp.wrapping_add(20480), v36, a5, a3, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v116 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v36, v136);
			v138 = bic_r(v36, v137);
			v139 = any(&v138);
			if v139 {
				v142 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v142);
				id5c1eaf1e1c26499(cx, fp.wrapping_add(20480), v138, v143, v106.wrapping_add(16u64), 16u32);
				v147 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v147.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v153 = v103.wrapping_add(8u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v154);
					(((v155.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v158 = (((v153 as u64)) as *const u32).read_unaligned();
					v159 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v158);
					(((v159.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v162 = (((v153 as u64)) as *const u32).read_unaligned();
					v163 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v162);
					(((v163.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v166 = (((v153 as u64)) as *const u32).read_unaligned();
					v167 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v166);
					(((v167.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v153 as u64)) as *const u32).read_unaligned();
					v171 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v170);
					(((v171.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v153 as u64)) as *const u32).read_unaligned();
					v175 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v174);
					(((v175.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v178);
					(((v179.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v153 as u64)) as *const u32).read_unaligned();
					v183 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v182);
					(((v183.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v153 as u64)) as *const u32).read_unaligned();
					v187 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v186);
					(((v187.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v190 = (((v153 as u64)) as *const u32).read_unaligned();
					v191 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v190);
					(((v191.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v194 = (((v153 as u64)) as *const u32).read_unaligned();
					v195 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v194);
					(((v195.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v153 as u64)) as *const u32).read_unaligned();
					v199 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v198);
					(((v199.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v153 as u64)) as *const u32).read_unaligned();
					v203 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v202);
					(((v203.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v206 = (((v153 as u64)) as *const u32).read_unaligned();
					v207 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v206);
					(((v207.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v210 = (((v153 as u64)) as *const u32).read_unaligned();
					v211 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v210);
					(((v211.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v153 as u64)) as *const u32).read_unaligned();
					v215 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v214);
					(((v215.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v153 as u64)) as *const u32).read_unaligned();
					v219 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v218);
					(((v219.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v153 as u64)) as *const u32).read_unaligned();
					v223 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v222);
					(((v223.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v153 as u64)) as *const u32).read_unaligned();
					v227 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v226);
					(((v227.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v153 as u64)) as *const u32).read_unaligned();
					v231 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v230);
					(((v231.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v153 as u64)) as *const u32).read_unaligned();
					v235 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v234);
					(((v235.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v153 as u64)) as *const u32).read_unaligned();
					v239 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v238);
					(((v239.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v153 as u64)) as *const u32).read_unaligned();
					v243 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v242);
					(((v243.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v153 as u64)) as *const u32).read_unaligned();
					v247 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v246);
					(((v247.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v153 as u64)) as *const u32).read_unaligned();
					v251 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v250);
					(((v251.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v153 as u64)) as *const u32).read_unaligned();
					v255 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v254);
					(((v255.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v153 as u64)) as *const u32).read_unaligned();
					v259 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v258);
					(((v259.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v153 as u64)) as *const u32).read_unaligned();
					v263 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v262);
					(((v263.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v153 as u64)) as *const u32).read_unaligned();
					v267 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v266);
					(((v267.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v153 as u64)) as *const u32).read_unaligned();
					v271 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v270);
					(((v271.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v153 as u64)) as *const u32).read_unaligned();
					v275 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v274);
					(((v275.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v153 as u64)) as *const u32).read_unaligned();
					v279 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v278);
					(((v279.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v153 as u64)) as *const u32).read_unaligned();
					v283 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v138, v87, v282);
					v284 = (((v153 as u64)) as *const u32).read_unaligned();
					v285 = ie8accc0db7458ac2(cx, fp.wrapping_add(20480), v138, v94, v284);
					v287 = (((v285.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					iae06defb75dc974f(cx, fp.wrapping_add(20480), v138, v283, v287);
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

/// `k0_relation`, called.
pub(super) unsafe fn ibd88ce3fd37af27c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = iaa08be66189b09b4(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = iee3f270e7e063d1e(cx, fp.wrapping_add(2048), v21, a0, v10);
			{ let v: R<4> = v24; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `consolidate_count_items_inner`, called.
pub(super) unsafe fn ibdeff0afbf5ad871(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i97bf5dd4b141ac11(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts_items_inner`, called.
pub(super) unsafe fn ibe32e4f9cefca968(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i5c1793b933e097fb(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_cost`, called.
pub(super) unsafe fn ibe48eacab73dc362(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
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

/// `merge_encplan_items_inner`, called.
pub(super) unsafe fn ibf1717d42770bed1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i2b9cf2144dee9e31(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i09d070096ed24817(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i562e371dbf4a059a(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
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
		i616cddc5963ecefb(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_dict`, called.
pub(super) unsafe fn ibf183536ff1cd7b5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (fp as u64).wrapping_add(8192);
		v24 = (fp as u64).wrapping_add(10240);
		i9cbe45babea92f18(cx, fp.wrapping_add(15360), v3, v15, v16);
		v26 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `wv_same`, called.
pub(super) unsafe fn ibf68f5464c6a1598(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v55: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v75: u32;
	'b3: {
		v1 = k;
		v18 = 0u32;
		v22 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a10), splat(0u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v30 = iff39866c657b96e9(cx, fp.wrapping_add(11264), v1, a1, v29, a11);
		v31 = ie64a223f941578a7(cx, fp.wrapping_add(11264), v1, a1, a4, a6, a10, a11, a12);
		v32 = ceq_r(v31, a9);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(v30, splat(8u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = add_r(a8, splat(8u32 as u32));
			v44 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v41), 1);
			v46 = bsl_r(v34, ceq_r(v40, v44), v32);
			(v49, v50, v51, v52) = (v1, 0u32, splat(v18 as u32), v46);
			break 'b3;
		} else {
			(v49, v50, v51, v52) = (v1, 0u32, splat(v18 as u32), v32);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v53 = any(&v49);
			if v53 {
				v57 = add_r(a8, splat(8u32 as u32));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v57), 1);
				v61 = bsl_r(v49, v60, v51);
				v64 = and_r(clt_r(splat(v50 as u32), v61), v52);
				v65 = and_r(v49, v64);
				v66 = any(&v65);
				if v66 {
					v69 = i57b350bb7b68c33a(cx, fp.wrapping_add(11264), v65, a0, a1, a2, a3, a4, a5, a6, a7, a8, v50);
					v70 = i57b350bb7b68c33a(cx, fp.wrapping_add(11264), v65, a0, a1, a2, a3, a4, a5, a6, a10, v30, v50);
					v72 = bsl_r(v65, eq64(v69, v70), v52);
					if v66 {
						v75 = v50.wrapping_add(1u32);
						(v49, v50, v51, v52) = (v65, v75, v61, v72);
						continue 'l3;
					} else {
						v55 = v72;
						break 'b8;
					}
				} else {
					v55 = v52;
					break 'b8;
				}
			} else {
				v55 = v52;
				break 'b8;
			}
		}
		return v55;
	}
}

/// `drop_parts_header_inner`, called.
pub(super) unsafe fn ibf92ca2ee77745e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(20480), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v58 = i8cf16ad617cd3884(cx, fp.wrapping_add(20480), v5, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i17089158143bacd6(cx, fp.wrapping_add(20480), v5, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v48) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v105 = (((v69.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				if ((((v105.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v111 = v66.wrapping_add(8u64);
					v112 = (((v111 as u64)) as *const u32).read_unaligned();
					v113 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v101, v50, v112);
					v115 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v117 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v101, v50, ((v115 as u32)));
					icee3a44c43c7cc57(cx, fp.wrapping_add(20480), v101, v113, v117);
					v119 = (((v111 as u64)) as *const u32).read_unaligned();
					v120 = ifa2d98e645295ed8(cx, fp.wrapping_add(20480), v101, v50, v119);
					v121 = (((v111 as u64)) as *const u32).read_unaligned();
					v122 = ie8accc0db7458ac2(cx, fp.wrapping_add(20480), v101, v57, v121);
					v124 = (((v122.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					iae06defb75dc974f(cx, fp.wrapping_add(20480), v101, v120, v124);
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

/// `clif_f17_group`, called.
pub(super) unsafe fn ibfd5535da09f838a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `ix_less`, called.
pub(super) unsafe fn ibfe1c4f7b3dbf26e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(v21); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i473087fafb114497(cx, fp.wrapping_add(12288), v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i4a7f40e7e22485ff(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words2(a1); let w1 = words2(v46); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i4a7f40e7e22485ff(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words2(a2); let w1 = words2(v49); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 2])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i4a7f40e7e22485ff(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words2(a1); let w1 = words2(v124); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i4a7f40e7e22485ff(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words2(a2); let w1 = words2(v127); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
					v162 = lo::<2, 4>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `pcol_whole`, called.
pub(super) unsafe fn ibfe462a14f1dfc84(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v16 = idd10507eed4aa7af(cx, fp.wrapping_add(1536), v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<2, 4>(cat_w(v14, R([vdupq_n_u32(0); 2]))), splat(63)));
				v30 = idd10507eed4aa7af(cx, fp.wrapping_add(1536), v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i00b28b24149ce410(cx, fp.wrapping_add(0), v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `consolidate_encwords_items`'s chunk of every lane.
pub(super) unsafe fn ibfefa17485a41d9b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i250bc43518921d45(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

