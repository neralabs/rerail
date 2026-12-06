//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_encwords_items_inner`, called.
pub(super) unsafe extern "C" fn i14f0fd1ea422384f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i77832fb90c45d2bd(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, v149);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i1545fb5c27d424fd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i7b905aa3e59f7869(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2[0], a2[1]);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i9d194d100fca7650(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `phase_segments`, called.
pub(super) unsafe extern "C" fn i15519931cd59bad7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v76: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v135: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v131: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v20;
			break 'b3;
		} else {
			v31 = v18;
			break 'b3;
		}
	}
	'b6: {
		v32 = cgt_r(a2, splat(0u32 as u32));
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v39 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32))));
			v42 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v34, v39), 1);
			v44 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a2));
			v47 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v34, v44), 1);
			v48 = ib32e29bcb0c0a116(cx, fp.wrapping_add(10240), v34[0], v34[1], a0, v42[0], v42[1], v47[0], v47[1]);
			v50 = bsl_r(v34, ceq_r(v48, splat((0i64 as i32) as u32)), v32);
			v53 = v50;
			break 'b6;
		} else {
			v53 = v32;
			break 'b6;
		}
	}
	'b9: {
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v59 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			stg_u32_o((0u64.wrapping_add((v16 as u64))) as *mut u8, v59, 1, v55, splat((0i64 as i32) as u32));
			v65 = v55;
			break 'b9;
		} else {
			v65 = v7;
			break 'b9;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v74 = any(&v71);
				if v74 {
					'b20: {
						v84 = clt_r(v72, splat(v24 as u32));
						v85 = v84;
						v86 = and_r(v71, v85);
						v87 = any(&v86);
						if v87 {
							'b23: {
								v90 = ceq_r(v72, a2);
								v91 = v90;
								v92 = bic_r(v86, v91);
								v93 = any(&v92);
								if v93 {
									v102 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v72));
									v105 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v92, v102), 1);
									v107 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a2));
									v110 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v92, v107), 1);
									v111 = { let c0: R<4> = splat64(a0 as u64); i17e404ea7580ed52(cx, fp.wrapping_add(10240), v92[0], v92[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v110[0], v110[1]) };
									v113 = bsl_r(v92, ceq_r(v111, splat((0i64 as i32) as u32)), v90);
									v116 = v113;
									break 'b23;
								} else {
									v116 = v90;
									break 'b23;
								}
							}
							v117 = bsl_r(v86, v116, v84);
							v96 = v117;
							break 'b20;
						} else {
							v96 = v84;
							break 'b20;
						}
					}
					v97 = v96;
					v98 = and_r(v71, v97);
					v99 = any(&v98);
					if v99 {
						v120 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v72));
						v123 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v98, v120), 1);
						v124 = { let c0: R<4> = splat64(a0 as u64); i75ebca1071f39edf(cx, fp.wrapping_add(10240), v98[0], v98[1], c0[0], c0[1], c0[2], c0[3], v123[0], v123[1]) };
						v126 = bsl_r(v98, add_r(v73, v124), v73);
						v127 = bic_r(v98, v65);
						v128 = any(&v127);
						if v128 {
							v131 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v127, v131, v126);
							continue 'l12;
						} else {
							v76 = v126;
							break 'b17;
						}
					} else {
						v76 = v73;
						break 'b17;
					}
				} else {
					v76 = v73;
					break 'b17;
				}
			}
			'b26: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					{ let a = [(v16.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b26;
				} else {
					break 'b26;
				}
			}
			v139 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
			v141 = add64(splat64(v16 as u64), cat_w(v139, R([vdupq_n_u32(0); 2])));
			v142 = v77;
			v143 = bic_r(v66, v142);
			v144 = v78;
			v145 = bic_r(v143, v144);
			stg_u32_o((0u64.wrapping_add((v16 as u64))) as *mut u8, v139, 1, v66, bsl_r(v143, bsl_r(v145, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i15804f787bce0593(cx: Cx) {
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
	i14f0fd1ea422384f(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `replace_rows_replace_items`'s chunk of every lane.
pub(super) unsafe fn i160e40c291f52e11(cx: Cx) {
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
	i55e968a65626fc47(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `layer_kills_n`, called.
pub(super) unsafe extern "C" fn i163d3be5934b6f52(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = idba2a47d9283e500(cx, fp.wrapping_add(3072), v1[0], v1[1], v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i1675b8b2c6eb6c00(cx: Cx) {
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
	i1cfbfd36d8bf3e68(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_join_write_items`'s chunk of every lane.
pub(super) unsafe fn i169940e76b9fc905(cx: Cx) {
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
	i660f0c871fc06cd2(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe extern "C" fn i16df2842cbbc7981(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v16: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v166: u32;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v218: u32;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v207: R<2>;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v252: R<2>;
	let mut v188: R<2>;
	let mut v190: u32;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v244: u32;
	v16 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(23040), v16[0], v16[1]);
	v67 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i21caf6f2fed31640(cx, fp.wrapping_add(23040), v16[0], v16[1], a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23040), v16[0], v16[1], v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v16, v111);
			v113 = bic_r(v16, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(23040), v113[0], v113[1], v64, v117);
					v120 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v121 = ie1a04c412fb097b9(cx, fp.wrapping_add(23040), v113[0], v113[1], v64, v120);
					v123 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v124 = ie1a04c412fb097b9(cx, fp.wrapping_add(23040), v113[0], v113[1], v64, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = v124.wrapping_add(324u64);
					v128 = (((v127 as u64)) as *const u32).read_unaligned();
					v129 = (((v127 as u64)) as *const u32).read_unaligned();
					v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v104), splat(0u32 as u32))));
					if ((v126 == 0u32)) {
						v138 = (((v118.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v138 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
						v141 = (((v118.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v143 = add_r(splat(v141 as u32), mul_r(splat(4u32 as u32), v139));
						v146 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v143), 1);
						v147 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v138 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
						(v151, v152, v153) = (v146, v147, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v126 == 1u32)) {
							v156 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v158 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v104));
							v161 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v158), 1);
							(v151, v152, v153) = (v161, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v126 == 2u32)) {
								'b29: {
									v166 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v166 == 1u32)) {
										v184 = (((v118.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
										v187 = v184;
										break 'b29;
									} else {
										v187 = 0u32;
										break 'b29;
									}
								}
								v188 = add_r(splat(v187 as u32), v104);
								v190 = (((v118.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v192 = add_r(splat(v190 as u32), mul_r(splat(4u32 as u32), v188));
								v195 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v192), 1);
								(v151, v152, v153) = (v195, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b30: {
									v170 = (((v118.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v171 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v170 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v173 = (((v118.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v175 = add_r(splat(v173 as u32), mul_r(splat(4u32 as u32), v171));
									v178 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v175), 1);
									v180 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v180 != 0u32)) {
										v198 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v199 = ie1a04c412fb097b9(cx, fp.wrapping_add(23040), v113[0], v113[1], v64, v198);
										v202 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v170 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
										v205 = ldg_u32_o((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v113, v202), 1);
										v209 = v205;
										break 'b30;
									} else {
										v207 = bsl_r(v113, { let w0 = words2(v104); let w1 = words2(splat(v170 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
										v209 = v207;
										break 'b30;
									}
								}
								v213 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v209), splat(1u32 as u32))));
								v216 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v213), 1);
								(v151, v152, v153) = (v178, v209, v216);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v114 {
						if ((0u32 < v128)) {
							v218 = 0u32;
							'l26: loop {
								v219 = 4u32.wrapping_mul(v218);
								v220 = add_r(v133, splat(v219 as u32));
								{ let i = words2(v220); stj_u32(v113, splat(0u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v114 {
									v244 = v218.wrapping_add(1u32);
									if v114 {
										if ((v244 < v128)) {
											v218 = v244;
											continue 'l26;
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
					} else {
						break 'b21;
					}
				}
				v225 = add_r(v133, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v225, 1, v113, v151);
				v229 = add_r(v133, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v229, 1, v113, v152);
				v233 = add_r(v133, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v233, 1, v113, splat(1u32 as u32));
				if ((v128 > 4u32)) {
					v252 = add_r(v133, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v252, 1, v113, v153);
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

/// `consolidate_passes`'s chunk of every lane.
pub(super) unsafe fn i1711dafd7d385ea0(cx: Cx) {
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
	i7eb06a24bab953f6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `consolidate_header`'s chunk of every lane.
pub(super) unsafe fn i17257e2dd292264e(cx: Cx) {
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
	ia4389f8dad748141(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `cand_key`, called.
pub(super) unsafe extern "C" fn i17be395201dbd5ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<4>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v38 = add64(v35, splat64(a5.wrapping_sub(v36) as u64));
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = clt_r(a4, splat(v12 as u32));
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = ib1b0755983e49cd7(cx, fp.wrapping_add(8192), v15[0], v15[1], a0, a1, a4[0], a4[1]);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i413f8cded06b9771(cx, fp.wrapping_add(8192), v26[0], v26[1], a0, a2, a3, v23[0], v23[1], a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `src_cmp`, called.
pub(super) unsafe extern "C" fn i17e404ea7580ed52(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v28: R<2>;
	let mut v60: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32_o(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22, v23) = (v1, 0u32, splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(splat(v20 as u32), v17);
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = lda_u64(v14, v33);
					v41 = lda_u8(add64(v37, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v33);
					v42 = v41;
					v43 = ic6102d4e122cd71c(cx, fp.wrapping_add(9216), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1]);
					v44 = ic6102d4e122cd71c(cx, fp.wrapping_add(9216), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v42[0], v42[1]);
					v46 = ne64(v43, v44);
					v47 = and_r(v33, v46);
					v49 = lt64s(v43, v44);
					v50 = and_r(v47, v49);
					v51 = bic_r(v47, v49);
					v53 = bsl_r(v51, splat((1i64 as i32) as u32), bsl_r(v50, splat((-1i64 as i32) as u32), v21));
					v54 = bsl_r(v47, v53, v22);
					v55 = orr_r(v23, v47);
					v56 = bic_r(v33, v55);
					v57 = any(&v56);
					if v57 {
						v60 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23) = (v56, v60, v53, v54, v55);
						continue 'l1;
					} else {
						(v26, v27) = (v55, v54);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i180e870bba91c55c(cx: Cx) {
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
	ib458e722137bad96(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `replace_rows_clear_inner`, called.
pub(super) unsafe extern "C" fn i18169715519cc7c3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v8[0], v8[1]);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v8[0], v8[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v8[0], v8[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v106 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v113 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v114 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v102[0], v102[1], v53, v113);
						v116 = (((v114.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v117 = 320u32.wrapping_add(v116);
						v119 = (((v114.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v121 = v117.wrapping_sub(v119).checked_div(4u32).unwrap_or(0);
						v124 = v121;
						break 'b12;
					} else {
						v124 = 0u32;
						break 'b12;
					}
				}
				v126 = clt_r(v93, splat(v124 as u32));
				v127 = and_r(v102, v126);
				v128 = any(&v127);
				if v128 {
					v130 = v67.wrapping_add(8u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v127[0], v127[1], v53, v131);
					v133 = (((v130 as u64)) as *const u32).read_unaligned();
					v134 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v127[0], v127[1], v53, v133);
					v136 = (((v134.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v138 = add_r(splat(v136 as u32), mul_r(splat(4u32 as u32), v93));
					stg_u32_o((0u64.wrapping_add((v132 as u64))) as *mut u8, v138, 1, v127, splat(0u32 as u32));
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

/// `ic_run_start`, called.
pub(super) unsafe extern "C" fn i181d04fa6a7e4cef(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i729336f92c7873b8(cx, fp.wrapping_add(1536), v22[0], v22[1], a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe extern "C" fn i1851b50bc07d9d0e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i39b8eff9dd523508(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, v149);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_clear`'s chunk of every lane.
pub(super) unsafe fn i18695361522dab80(cx: Cx) {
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
	i7571ff55c68f6a92(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn i1885cd4e547290c2(cx: Cx) {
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
	ia06ad6d6b9306755(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_ranks_inner`, called.
pub(super) unsafe extern "C" fn i18c1fa73848f932f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: R<2>;
	let mut v239: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(97280), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(97280), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(97280), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (fp as u64).wrapping_add(19968);
					v106 = (fp as u64).wrapping_add(26624);
					i7da6701b559a7de3(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v67, v70, false);
					v108 = (fp as u64).wrapping_add(116736);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v108 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v115);
					v117 = (fp as u64).wrapping_add(35328);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(97280), v102[0], v102[1], v116, v112);
					v119 = (fp as u64).wrapping_add(100352);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v119 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v125 = (((v117.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v126);
					v128 = (fp as u64).wrapping_add(37632);
					v130 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(97280), v102[0], v102[1], v53, v130);
					v132 = (fp as u64).wrapping_add(97280);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(40960);
					if646ffe564e7d69c(cx, fp.wrapping_add(97280), v102[0], v102[1], v131, v105, v136);
					v139 = (fp as u64).wrapping_add(122880);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v139 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v143 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v145 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v147 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v149 = clt_r(v93, splat(v147 as u32));
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						i746e90b0e015997c(cx, fp.wrapping_add(97280), v150[0], v150[1], v105, v113, v128, v127, v93[0], v93[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v158 = (((v132 as u64)) as *const u64).read_unaligned();
					v160 = (((v158.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v162 = clt_r(v93, splat(v160 as u32));
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v167 = (((v132 as u64)) as *const u64).read_unaligned();
						v168 = (fp as u64).wrapping_add(97304);
						v169 = (((v168 as u64)) as *const u32).read_unaligned();
						v170 = (fp as u64).wrapping_add(97324);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						v172 = fla((fp as u64).wrapping_add(99840), 16);
						stj_u64(v163, splat64(v167 as u64), |j| (((fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v169 as u32), |j| (((fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v163, splat(v171 as u32), |j| (((fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v179 = fla((fp as u64).wrapping_add(44288), 16);
						cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(99840), &v163, 16);
						core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
						v182 = (((v132 as u64)) as *const u64).read_unaligned();
						v184 = (((v182.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v185 = { let c0: R<2> = splat(v184 as u32); iab917a0eebadf4fa(cx, fp.wrapping_add(97280), v163[0], v163[1], v179[0], v179[1], v179[2], v179[3], c0[0], c0[1], v93[0], v93[1]) };
						v187 = add_r(splat(v125 as u32), mul_r(splat(4u32 as u32), v185));
						stg_u32_o((0u64.wrapping_add((v123 as u64))) as *mut u8, v187, 1, v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = (fp as u64).wrapping_add(44800);
				i4faca9d74034b983(cx, fp.wrapping_add(97280), v102[0], v102[1], v105);
				v195 = (fp as u64).wrapping_add(112640);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (fp as u64).wrapping_add(51712);
				i4faca9d74034b983(cx, fp.wrapping_add(97280), v102[0], v102[1], v105);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
				v205 = (((v132 as u64)) as *const u64).read_unaligned();
				v207 = (((v205.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v210 = clt_r(v93, splat(v203.wrapping_mul(v207) as u32));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = (fp as u64).wrapping_add(67584);
					i473e21d93e5544fc(cx, fp.wrapping_add(97280), v211[0], v211[1], v105, v127);
					v216 = (fp as u64).wrapping_add(134144);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					v218 = (fp as u64).wrapping_add(58624);
					iacba2f049a7e662a(cx, fp.wrapping_add(97280), v211[0], v211[1], v128, v214, v127);
					v220 = (fp as u64).wrapping_add(124928);
					core::ptr::copy((v220 as u64) as *const u8, (v218 as u64) as *mut u8, 280);
					v222 = (fp as u64).wrapping_add(82688);
					i4faca9d74034b983(cx, fp.wrapping_add(97280), v211[0], v211[1], v105);
					core::ptr::copy((v195 as u64) as *const u8, (v222 as u64) as *mut u8, 216);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = (fp as u64).wrapping_add(89600);
					i4faca9d74034b983(cx, fp.wrapping_add(97280), v211[0], v211[1], v105);
					core::ptr::copy((v195 as u64) as *const u8, (v226 as u64) as *mut u8, 216);
					v230 = (((v226.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v231 = v225.wrapping_add(v230);
					core::ptr::copy((v113 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v233 = (((v132 as u64)) as *const u64).read_unaligned();
					v235 = (((v233.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v237 = i22033377b93ecf9d(cx, fp.wrapping_add(97280), v211[0], v211[1], v218, v231.wrapping_mul(v235), v93[0], v93[1]);
					v239 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v237));
					stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v239, 1, v211, v93);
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

/// `merge_enc_items_inner`, called.
pub(super) unsafe extern "C" fn i18da5398ca70c4db(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = ib06b3130c140a8f5(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, v149);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `seq_b`, called.
pub(super) unsafe extern "C" fn i19111c1204846a3b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u64;
	'b3: {
		v0 = k;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		if ((a2 == 0u32)) {
			v40 = 3u32;
			break 'b3;
		} else {
			v40 = 4u32;
			break 'b3;
		}
	}
	v51 = (((v25.wrapping_add(((v29.wrapping_add(v27.wrapping_add(a1).wrapping_mul(v31).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v52 = v51.wrapping_add(a2);
	v58 = v33.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v35).wrapping_add(0u32).wrapping_mul(64u32));
	v59 = (fp as u64).wrapping_add(5120);
	(((v59.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v59.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v59.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v59.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v52);
	(((v59.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v58);
	(((v59.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(64u32);
	return ;
}

/// `enc_row`, called.
pub(super) unsafe extern "C" fn i195d148639e8d805(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v24: u32;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v10.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(v14.wrapping_add(a1).wrapping_mul(v16).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
	return v24.checked_rem(v16).unwrap_or(0);
}

/// `scan_item`, called.
pub(super) unsafe extern "C" fn i199f58e241edc42e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v212: R<4>;
	let mut v216: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v26 = clt_r(a4, a3);
		v27 = and_r(v4, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla((fp as u64).wrapping_add(1280), 32);
			v32 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v27);
			v33 = fla((fp as u64).wrapping_add(2304), 24);
			v34 = (l64(v32)[first(&v27) & 7] as u64);
			i4ea2f77887995d0e(cx, fp.wrapping_add(8704), v27[0], v27[1], v34, a4[0], a4[1]);
			v36 = fla((fp as u64).wrapping_add(11264), 24);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(11264), &v27, 24);
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(11264), iota(0), 24), &v27, 24);
			v39 = fla((fp as u64).wrapping_add(7680), 32);
			v40 = add64(v39, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v27, 24);
			stj_u8(v27, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v27, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v27, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v51 = v27;
			break 'b3;
		} else {
			v51 = v11;
			break 'b3;
		}
	}
	v52 = bic_r(v4, v51);
	v53 = any(&v52);
	if v53 {
		'b8: {
			v55 = sub_r(a4, a3);
			v57 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v61 = ceq_r(v55, splat(0u32 as u32));
			v62 = and_r(v52, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((fp as u64).wrapping_add(1280), 32);
				v67 = 328u32.wrapping_add(v57);
				v68 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v62, 24);
				stj_u64(v62, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v71 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v62, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v73 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v62, splat(v67 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v75 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v62, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v77 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v62, 24);
				v79 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v62, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v62, 24);
				v82 = bsl_r(v62, splat(320u32 as u32), splat(4294967295u32 as u32));
				v83 = fla((fp as u64).wrapping_add(7680), 32);
				v84 = add64(v83, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v62, 24);
				stj_u8(v62, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v62, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v62, v82, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v93 = orr_r(v51, v62);
				(v96, v97) = (v93, v82);
				break 'b8;
			} else {
				(v96, v97) = (v51, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v98 = bic_r(v52, v96);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v102 = ceq_r(v55, splat(1u32 as u32));
				v103 = and_r(v98, v102);
				v104 = any(&v103);
				if v104 {
					v107 = fla((fp as u64).wrapping_add(1280), 32);
					v108 = 328u32.wrapping_add(v57);
					v109 = v108.wrapping_add(v59);
					v110 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v103, 24);
					stj_u64(v103, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v113 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v103, splat(v108 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v115 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v103, splat(v109 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v117 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v119 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v103, 24);
					v121 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9472), &v103, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v103, 24);
					v124 = bsl_r(v103, splat(324u32 as u32), v97);
					v125 = fla((fp as u64).wrapping_add(7680), 32);
					v126 = add64(v125, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v103, 24);
					stj_u8(v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v103, v124, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v135 = orr_r(v96, v103);
					v138 = v135;
					break 'b13;
				} else {
					v138 = v96;
					break 'b13;
				}
			}
			v139 = bic_r(v98, v138);
			v140 = any(&v139);
			if v140 {
				'b18: {
					v142 = sub_r(v55, splat(2u32 as u32));
					v143 = R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-1))));
					v145 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v143));
					v146 = and_r(v142, splat(1));
					v148 = add_r(v145, mul_r(splat(4u32 as u32), v146));
					v151 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v139, v148), 1);
					v152 = ceq_r(v146, splat(1u32 as u32));
					v153 = v152;
					v154 = bic_r(v139, v153);
					v156 = add_r(v145, bsl_r(v154, splat(0u32 as u32), splat(4u32 as u32)));
					v157 = ceq_r(v151, splat(4294967295u32 as u32));
					v158 = and_r(v157, splat(1));
					v163 = cne_r(bsl_r(v154, and_r(orr_r(v157, ceq_r(v151, splat(4294967294u32 as u32))), splat(1)), v158), R([vdupq_n_u32(0); 2]));
					v165 = ceq_r(v163, R([vdupq_n_u32(0); 2]));
					v166 = and_r(v139, v165);
					v167 = any(&v166);
					if v167 {
						v170 = fla((fp as u64).wrapping_add(1280), 32);
						v171 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v166, 24);
						stj_u64(v166, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v174 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v166, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v176 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v166, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v178 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v166, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v166, 24);
						v182 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(9472), &v166, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(9472), iota(0), 24), &v166, 24);
						v185 = fla((fp as u64).wrapping_add(7680), 32);
						v186 = add64(v185, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v166, 24);
						stj_u8(v166, and_r(v163, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v166, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v166, v156, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v195 = orr_r(v138, v166);
						v198 = v195;
						break 'b18;
					} else {
						v198 = v138;
						break 'b18;
					}
				}
				v199 = bic_r(v139, v198);
				v200 = any(&v199);
				if v200 {
					'b23: {
						v202 = fla((fp as u64).wrapping_add(3840), 56);
						v203 = fla((fp as u64).wrapping_add(5632), 56);
						v204 = (l64(a0)[first(&v199) & 7] as u64);
						v206 = eq64(a0, splat64(v204 as u64));
						v207 = bic_r(v199, v206);
						v208 = any(&v207);
						if v208 {
							i6111b1bc7ae61729(cx, fp.wrapping_add(8704), v199[0], v199[1], a0[0], a0[1], a0[2], a0[3], v143[0], v143[1]);
							v212 = fla((fp as u64).wrapping_add(12288), 56);
							cpyb((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(12288), &v199, 56);
							break 'b23;
						} else {
							i8ed2512fbba74631(cx, fp.wrapping_add(8704), v199[0], v199[1], v204, v143[0], v143[1]);
							v216 = fla((fp as u64).wrapping_add(12288), 56);
							cpyb((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(12288), &v199, 56);
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v199, 56);
					v220 = and_r(v199, v153);
					v221 = bic_r(v199, v153);
					v222 = fla((fp as u64).wrapping_add(3890), 56);
					v223 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v224 = and_r(v223, splat(1));
					v225 = fla((fp as u64).wrapping_add(3888), 56);
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v229 = cne_r(bsl_r(v221, and_r(v226, splat(1)), v224), R([vdupq_n_u32(0); 2]));
					v230 = orr_r(v152, v157);
					v231 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v221, v202, add64(v202, splat64(24u64 as u64)))), &v199, 24);
					v235 = fla((fp as u64).wrapping_add(7680), 32);
					v236 = add64(v235, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v199, 24);
					stj_u8(v199, and_r(v229, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v199, and_r(v230, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v199, v156, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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

