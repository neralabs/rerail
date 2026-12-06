//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `work_of`, called.
pub(super) unsafe extern "C" fn i9bfe04c43c9cc5c3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v68: u64;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v30 = 4u32.wrapping_mul(a1);
	v33 = (64u32.wrapping_add(v30).wrapping_add(63u32) & v23);
	v36 = (v33.wrapping_add(v30).wrapping_add(63u32) & v23);
	v39 = (v36.wrapping_add(v30).wrapping_add(63u32) & v23);
	v41 = 4u32.wrapping_mul(v29.wrapping_add(1u32));
	v44 = (v39.wrapping_add(v41).wrapping_add(63u32) & v23);
	v47 = (v44.wrapping_add(v41).wrapping_add(63u32) & v23);
	v50 = (v47.wrapping_add(v30).wrapping_add(63u32) & v23);
	v53 = (v50.wrapping_add(v30).wrapping_add(63u32) & v23);
	v56 = (v53.wrapping_add(v30).wrapping_add(63u32) & v23);
	v58 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v61 = (v56.wrapping_add(v58).wrapping_add(63u32) & v23);
	v64 = (v61.wrapping_add(v30).wrapping_add(63u32) & v23);
	v67 = (v64.wrapping_add(v58).wrapping_add(63u32) & v23);
	v68 = (fp as u64).wrapping_add(3072);
	(((v68.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v26);
	(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v68.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v29);
	(((v68.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(64u32);
	(((v68.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v33);
	(((v68.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v36);
	(((v68.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v39);
	(((v68.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v44);
	(((v68.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v68.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v50);
	(((v68.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v68.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v68.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v61);
	(((v68.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v68.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v67);
	return ;
}

/// `own_get`, called.
pub(super) unsafe extern "C" fn i9c194e786bb7ae0f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = iff06ca1a26d8577a(cx, fp.wrapping_add(8704), v15[0], v15[1], v19[0], v19[1], v19[2], v19[3], v28[0], v28[1], a2[0], a2[1]);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = { let c0: R<2> = add_r(v37, splat(40u32 as u32)); i8bb9e39b2f02adf4(cx, fp.wrapping_add(10240), v16[0], v16[1], v35[0], v35[1], v35[2], v35[3], c0[0], c0[1], a1[0], a1[1], a2[0], a2[1]) };
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn i9c90937cac449c9c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v36: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = i6b481d943511b1c3(cx, fp.wrapping_add(7168), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], v28[0], v28[1]);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 2]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = i30981bcffd83afe6(cx, fp.wrapping_add(7168), v54[0], v54[1], v47[0], v47[1], v47[2], v47[3]);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i29cf5dd345e018a2(cx, fp.wrapping_add(0), v6[0], v6[1], v16, a1[0], a1[1]);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `cand_key`, called.
pub(super) unsafe extern "C" fn i9cae4712e81a2dd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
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
			v19 = i2768994b428849aa(cx, fp.wrapping_add(8192), v15[0], v15[1], a0, a1, a4[0], a4[1]);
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
			v29 = i340e9baf2e9f9e49(cx, fp.wrapping_add(8192), v26[0], v26[1], a0, a2, a3, v23[0], v23[1], a5);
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

/// `consolidate_passes_inner`, called.
pub(super) unsafe extern "C" fn i9cc0e686cf5079a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v5: R<2>;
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
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u32;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(38400), v5[0], v5[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i386f64506821c5ba(cx, fp.wrapping_add(38400), v5[0], v5[1], a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(38400), v5[0], v5[1], a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(26624);
				ic55cce682c4e3bad(cx, fp.wrapping_add(38400), v100[0], v100[1], v51, v65, v68, true);
				v106 = (fp as u64).wrapping_add(57856);
				core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 208);
				core::ptr::copy((v104 as u64) as *const u8, (v103 as u64) as *mut u8, 208);
				v110 = (((v104.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = ie1a04c412fb097b9(cx, fp.wrapping_add(38400), v100[0], v100[1], v51, v112);
				v114 = (fp as u64).wrapping_add(35328);
				i9bfe04c43c9cc5c3(cx, fp.wrapping_add(38400), v100[0], v100[1], v113, v110);
				v116 = (fp as u64).wrapping_add(41472);
				core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 64);
				v119 = (((v114.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v121 = (((v114.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v123 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = ie1a04c412fb097b9(cx, fp.wrapping_add(38400), v100[0], v100[1], v51, v124);
				i06a71cb00f58c067(cx, fp.wrapping_add(38400), v100[0], v100[1], v103, v119, 12u32, v119, v121, v123, v110, v91[0], v91[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_index`, called.
pub(super) unsafe extern "C" fn i9cc9a44185b7eecc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: i32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v121: bool;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v131: u64;
	let mut v189: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v170: R<4>;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v322: u64;
	let mut v324: R<2>;
	let mut v177: u32;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: u8;
	let mut v239: bool;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: u64;
	let mut v341: R<2>;
	let mut v251: R<2>;
	let mut v258: R<2>;
	let mut v256: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v278: R<2>;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v289: R<2>;
	let mut v292: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v300: R<2>;
	let mut v303: u64;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: R<2>;
	let mut v314: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = ifc01423834167d0b(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1[0], a1[1]);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = { let c0: R<2> = sub_r(v81, splat(1u32 as u32)); i68d7264aa26c5a66(cx, fp.wrapping_add(4608), v84[0], v84[1], a0, c0[0], c0[1], a1[0], a1[1]) };
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b14: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				stg_u32_o((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))) as *mut u8, v107, 1, v18, v100);
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v115 {
						if ((0u32 < v118)) {
							(v123, v124, v125, v126) = (0u32, splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
							'l19: loop {
								'b27: {
									v131 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v123)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v131 == 0u64)) {
										(v139, v140, v141) = (v124, v125, v126);
										break 'b27;
									} else {
										if v115 {
											v145 = (v131 as u64);
											v146 = a0.wrapping_add(v145);
											v147 = ie1691c7da75cbff1(cx, fp.wrapping_add(4608), v114[0], v114[1], a0, a1[0], a1[1], v123);
											v155 = bsl_r(v114, and_r((lo::<2, 4>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v124);
											v158 = add64(splat64(v146 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v160 = { let a = at(0u64.wrapping_add((v146 as u64)), v155, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v114); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v161 = bsl_r(v114, v160, v125);
											v162 = (v145 as u64);
											v170 = bsl_w(v114, splat64(v162.wrapping_add(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v126);
											sta_u32(add64(splat64(a0 as u64), add64(v170, v108)), v114, v161);
											(v139, v140, v141) = (v155, v161, v170);
											break 'b27;
										} else {
											(v139, v140, v141) = (v124, v125, v126);
											break 'b27;
										}
									}
								}
								if v115 {
									v177 = v123.wrapping_add(1u32);
									if v115 {
										if ((v177 < v118)) {
											(v123, v124, v125, v126) = (v177, v139, v140, v141);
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
			v121 = any(&v18);
			if v121 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v189)) {
								(v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
								'l36: loop {
									'b44: {
										v232 = ie1691c7da75cbff1(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1[0], a1[1], v225);
										v233 = v232;
										v237 = (((a0.wrapping_add(((376u32.wrapping_add(v225) as u64))) as u64)) as *const u8).read_unaligned();
										v239 = (((v237 as u32)) == 1u32);
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										if v239 {
											v251 = bsl_r(v18, (lo::<2, 4>(v242)), v226);
											v258 = v251;
											break 'b44;
										} else {
											v256 = bsl_r(v18, eor_r(((lo::<2, 4>(v240))), splat(2147483648u32 as u32)), v226);
											v258 = v256;
											break 'b44;
										}
									}
									'b47: {
										if v239 {
											v262 = bsl_r(v18, (lo::<2, 4>(shr64(v242, (32u64 as u32) % 64))), v227);
											v266 = v262;
											break 'b47;
										} else {
											v264 = bsl_r(v18, splat(0u32 as u32), v227);
											v266 = v264;
											break 'b47;
										}
									}
									'b50: {
										v267 = a0.wrapping_add(776u64);
										v270 = v267.wrapping_add(((16u32.wrapping_mul(v225) as u64)));
										v271 = { let a = [(v270 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v272 = bsl_r(v18, v271, v228);
										v274 = clt_r(v258, v272);
										v275 = and_r(v18, v274);
										v276 = any(&v275);
										if v276 {
											{ let b = bits(&v275); let xs = words2(v258); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v281 = v270.wrapping_add(4u64);
										v282 = { let a = [(v281 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v283 = bsl_r(v18, v282, v229);
										v285 = cgt_r(v258, v283);
										v286 = and_r(v18, v285);
										v287 = any(&v286);
										if v287 {
											{ let b = bits(&v286); let xs = words2(v258); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v292 = v270.wrapping_add(8u64);
										v293 = { let a = [(v292 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v294 = bsl_r(v18, v293, v230);
										v296 = clt_r(v266, v294);
										v297 = and_r(v18, v296);
										v298 = any(&v297);
										if v298 {
											{ let b = bits(&v297); let xs = words2(v266); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v292 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v303 = v270.wrapping_add(12u64);
										v304 = { let a = [(v303 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v305 = bsl_r(v18, v304, v231);
										v307 = cgt_r(v266, v305);
										v308 = and_r(v18, v307);
										v309 = any(&v308);
										if v309 {
											{ let b = bits(&v308); let xs = words2(v266); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v303 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v121 {
										v314 = v225.wrapping_add(1u32);
										if v121 {
											if ((v314 < v189)) {
												(v225, v226, v227, v228, v229, v230, v231) = (v314, v258, v266, v272, v283, v294, v305);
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
					v193 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v195 = a0.wrapping_add(((v193 as u64)));
					v198 = add64(splat64(v195 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v200 = { let a = at(0u64.wrapping_add((v195 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v203 = v200;
					v204 = ceq_r(v203, splat((0i64 as i32) as u32));
					v207 = and_r(v204, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v208 = bic_r(v18, v207);
					v209 = bsl_r(v208, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v210 = cne_r(v203, splat((0i64 as i32) as u32));
					v214 = and_r(v210, ceq_r(add_r(v203, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v215 = bic_r(v18, v214);
					v219 = sub_r(v209, bsl_r(v215, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v221 = cne_r(v219, splat((0i64 as i32) as u32));
					v222 = and_r(v18, v221);
					v223 = any(&v222);
					if v223 {
						v322 = a0.wrapping_add(644u64);
						{ let a = [(v322 as u64); 8]; let xs = words2(v219); let ys = [0; 8]; let b = bits(&v222); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v328 = mul64(v40, splat64(((a2 as u64)) as u64));
				v329 = a0.wrapping_add(636u64);
				v330 = lo::<2, 4>(v328);
				v331 = { let a = [(v329 as u64); 8]; let xs = words2(v330); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v334 = clt_r(add_r(v331, v330), v331);
				v335 = bic_r(v18, v334);
				v336 = bsl_r(v335, splat(0u32 as u32), splat(1u32 as u32));
				v337 = a0.wrapping_add(640u64);
				{ let a = [(v337 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v328, (32u64 as u32) % 64))), v336)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_encplan_inner`, called.
pub(super) unsafe extern "C" fn i9cce60dbeb7d7a37(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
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
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(56320), v6[0], v6[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i386f64506821c5ba(cx, fp.wrapping_add(56320), v6[0], v6[1], a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(56320), v6[0], v6[1], a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26624);
					ic55cce682c4e3bad(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(75776);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 208);
					core::ptr::copy((v110 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					v116 = (((v110.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33280);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v119);
					v121 = (fp as u64).wrapping_add(35328);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(56320), v105[0], v105[1], v120, v116);
					v123 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
					core::ptr::copy((v121 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v126);
					v128 = (fp as u64).wrapping_add(37632);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v105[0], v105[1], v49, v130);
					v132 = (fp as u64).wrapping_add(56320);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(40960);
					if646ffe564e7d69c(cx, fp.wrapping_add(56320), v105[0], v105[1], v131, v109, v136);
					v139 = (fp as u64).wrapping_add(81920);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44288);
					ie391da092d9b9471(cx, fp.wrapping_add(56320), v105[0], v105[1], v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(87552);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 352);
					ifc25fa65a717631f(cx, fp.wrapping_add(56320), v105[0], v105[1], v142, v127, v74);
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

/// `k0_pass_header_inner`, called.
pub(super) unsafe extern "C" fn i9ce2526df4905add(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let mut v40: R<2>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v138: R<2>;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v150: u64;
	let mut v151: u32;
	let mut v157: u64;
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
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v291: u64;
	let mut v295: u32;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: u32;
	let mut v314: u64;
	let mut v317: u32;
	let mut v318: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v337: u32;
	let mut v338: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v345: u32;
	let mut v346: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v353: u32;
	let mut v354: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v377: u32;
	let mut v378: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v385: u32;
	let mut v386: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: u32;
	let mut v394: u64;
	let mut v397: u32;
	let mut v398: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v410: u64;
	let mut v413: u32;
	let mut v414: u64;
	let mut v417: u32;
	let mut v418: u64;
	let mut v421: u32;
	let mut v422: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v438: u32;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v452: u32;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u64;
	let mut v460: u32;
	let mut v461: u64;
	let mut v464: u32;
	let mut v465: u64;
	let mut v468: u32;
	let mut v469: u64;
	let mut v472: u32;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u32;
	let mut v501: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v516: u32;
	let mut v517: u64;
	let mut v520: u32;
	let mut v521: u64;
	let mut v524: u32;
	let mut v525: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v548: u32;
	let mut v549: u64;
	let mut v552: u32;
	let mut v553: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v560: u32;
	let mut v561: u64;
	let mut v564: u32;
	let mut v565: u64;
	let mut v568: u32;
	let mut v569: u64;
	let mut v572: u32;
	let mut v573: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v577: u64;
	let mut v581: u32;
	let mut v586: u64;
	let mut v587: u32;
	let mut v588: u64;
	let mut v591: u32;
	let mut v592: u64;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v600: u64;
	let mut v603: u32;
	let mut v604: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v611: u32;
	let mut v612: u64;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: u32;
	let mut v620: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: u32;
	let mut v628: u64;
	let mut v631: u32;
	let mut v632: u64;
	let mut v635: u32;
	let mut v636: u64;
	let mut v639: u32;
	let mut v640: u64;
	let mut v643: u32;
	let mut v644: u64;
	let mut v647: u32;
	let mut v648: u64;
	let mut v651: u32;
	let mut v652: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v659: u32;
	let mut v660: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v667: u32;
	let mut v668: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v675: u32;
	let mut v676: u64;
	let mut v679: u32;
	let mut v680: u64;
	let mut v683: u32;
	let mut v684: u64;
	let mut v687: u32;
	let mut v688: u64;
	let mut v691: u32;
	let mut v692: u64;
	let mut v695: u32;
	let mut v696: u64;
	let mut v699: u32;
	let mut v700: u64;
	let mut v703: u32;
	let mut v704: u64;
	let mut v707: u32;
	let mut v708: u64;
	let mut v711: u32;
	let mut v712: u64;
	let mut v715: u32;
	let mut v716: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v720: u64;
	let mut v724: u32;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u64;
	let mut v734: u32;
	let mut v735: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v863: u64;
	let mut v867: u32;
	let mut v872: u64;
	let mut v873: u32;
	let mut v874: u64;
	let mut v877: u32;
	let mut v878: u64;
	let mut v881: u32;
	let mut v882: u64;
	let mut v885: u32;
	let mut v886: u64;
	let mut v889: u32;
	let mut v890: u64;
	let mut v893: u32;
	let mut v894: u64;
	let mut v897: u32;
	let mut v898: u64;
	let mut v901: u32;
	let mut v902: u64;
	let mut v905: u32;
	let mut v906: u64;
	let mut v909: u32;
	let mut v910: u64;
	let mut v913: u32;
	let mut v914: u64;
	let mut v917: u32;
	let mut v918: u64;
	let mut v921: u32;
	let mut v922: u64;
	let mut v925: u32;
	let mut v926: u64;
	let mut v929: u32;
	let mut v930: u64;
	let mut v933: u32;
	let mut v934: u64;
	let mut v937: u32;
	let mut v938: u64;
	let mut v941: u32;
	let mut v942: u64;
	let mut v945: u32;
	let mut v946: u64;
	let mut v949: u32;
	let mut v950: u64;
	let mut v953: u32;
	let mut v954: u64;
	let mut v957: u32;
	let mut v958: u64;
	let mut v961: u32;
	let mut v962: u64;
	let mut v965: u32;
	let mut v966: u64;
	let mut v969: u32;
	let mut v970: u64;
	let mut v973: u32;
	let mut v974: u64;
	let mut v977: u32;
	let mut v978: u64;
	let mut v981: u32;
	let mut v982: u64;
	let mut v985: u32;
	let mut v986: u64;
	let mut v989: u32;
	let mut v990: u64;
	let mut v993: u32;
	let mut v994: u64;
	let mut v997: u32;
	let mut v998: u64;
	let mut v1001: u32;
	let mut v1002: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1006: u64;
	let mut v1010: u32;
	let mut v1015: u64;
	let mut v1016: u32;
	let mut v1017: u64;
	let mut v1020: u32;
	let mut v1021: u64;
	let mut v1024: u32;
	let mut v1025: u64;
	let mut v1028: u32;
	let mut v1029: u64;
	let mut v1032: u32;
	let mut v1033: u64;
	let mut v1036: u32;
	let mut v1037: u64;
	let mut v1040: u32;
	let mut v1041: u64;
	let mut v1044: u32;
	let mut v1045: u64;
	let mut v1048: u32;
	let mut v1049: u64;
	let mut v1052: u32;
	let mut v1053: u64;
	let mut v1056: u32;
	let mut v1057: u64;
	let mut v1060: u32;
	let mut v1061: u64;
	let mut v1064: u32;
	let mut v1065: u64;
	let mut v1068: u32;
	let mut v1069: u64;
	let mut v1072: u32;
	let mut v1073: u64;
	let mut v1076: u32;
	let mut v1077: u64;
	let mut v1080: u32;
	let mut v1081: u64;
	let mut v1084: u32;
	let mut v1085: u64;
	let mut v1088: u32;
	let mut v1089: u64;
	let mut v1092: u32;
	let mut v1093: u64;
	let mut v1096: u32;
	let mut v1097: u64;
	let mut v1100: u32;
	let mut v1101: u64;
	let mut v1104: u32;
	let mut v1105: u64;
	let mut v1108: u32;
	let mut v1109: u64;
	let mut v1112: u32;
	let mut v1113: u64;
	let mut v1116: u32;
	let mut v1117: u64;
	let mut v1120: u32;
	let mut v1121: u64;
	let mut v1124: u32;
	let mut v1125: u64;
	let mut v1128: u32;
	let mut v1129: u64;
	let mut v1132: u32;
	let mut v1133: u64;
	let mut v1136: u32;
	let mut v1137: u64;
	let mut v1140: u32;
	let mut v1141: u64;
	let mut v1144: u32;
	let mut v1145: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1149: u64;
	let mut v1153: u32;
	let mut v1158: u64;
	let mut v1159: u32;
	let mut v1160: u64;
	let mut v1163: u32;
	let mut v1164: u64;
	let mut v1167: u32;
	let mut v1168: u64;
	let mut v1171: u32;
	let mut v1172: u64;
	let mut v1175: u32;
	let mut v1176: u64;
	let mut v1179: u32;
	let mut v1180: u64;
	let mut v1183: u32;
	let mut v1184: u64;
	let mut v1187: u32;
	let mut v1188: u64;
	let mut v1191: u32;
	let mut v1192: u64;
	let mut v1195: u32;
	let mut v1196: u64;
	let mut v1199: u32;
	let mut v1200: u64;
	let mut v1203: u32;
	let mut v1204: u64;
	let mut v1207: u32;
	let mut v1208: u64;
	let mut v1211: u32;
	let mut v1212: u64;
	let mut v1215: u32;
	let mut v1216: u64;
	let mut v1219: u32;
	let mut v1220: u64;
	let mut v1223: u32;
	let mut v1224: u64;
	let mut v1227: u32;
	let mut v1228: u64;
	let mut v1231: u32;
	let mut v1232: u64;
	let mut v1235: u32;
	let mut v1236: u64;
	let mut v1239: u32;
	let mut v1240: u64;
	let mut v1243: u32;
	let mut v1244: u64;
	let mut v1247: u32;
	let mut v1248: u64;
	let mut v1251: u32;
	let mut v1252: u64;
	let mut v1255: u32;
	let mut v1256: u64;
	let mut v1259: u32;
	let mut v1260: u64;
	let mut v1263: u32;
	let mut v1264: u64;
	let mut v1267: u32;
	let mut v1268: u64;
	let mut v1271: u32;
	let mut v1272: u64;
	let mut v1275: u32;
	let mut v1276: u64;
	let mut v1279: u32;
	let mut v1280: u64;
	let mut v1283: u32;
	let mut v1284: u64;
	let mut v1287: u32;
	let mut v1288: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1292: u64;
	v40 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (fp as u64).wrapping_add(7936);
	v97 = (fp as u64).wrapping_add(13568);
	i31d3f8dd1a32d430(cx, fp.wrapping_add(20480), v40[0], v40[1], a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v103 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v104 = i386f64506821c5ba(cx, fp.wrapping_add(20480), v40[0], v40[1], a5, a3, a27);
	if ((v104 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v108 = ib72fbf7dfaf7b6f4(cx, fp.wrapping_add(20480), v40[0], v40[1], a5, a3, v104);
			v112 = a1.wrapping_add((((v104.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v115 = a2.wrapping_add(((v104.wrapping_mul(v94) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = a4.wrapping_add(v121);
			v123 = a5.wrapping_add(v121);
			v125 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v126 = (v125 != 0u32);
			if v126 {
				v133 = v126;
				break 'b5;
			} else {
				v130 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v131 = (v130 != 0u32);
				v133 = v131;
				break 'b5;
			}
		}
		if v133 {
			return ;
		} else {
			v138 = add_r(splat(a27.wrapping_sub(v108).wrapping_mul(8u32) as u32), a28);
			v143 = (((v122.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v145 = cge_r(v138, splat(v143 as u32));
			v146 = and_r(v40, v145);
			v147 = bic_r(v40, v146);
			v148 = any(&v147);
			if v148 {
				'b12: {
					v150 = v115.wrapping_add(16u64);
					v151 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v157 = v112.wrapping_add(16u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v158);
						(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v162 = (((v157 as u64)) as *const u32).read_unaligned();
						v163 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v162);
						(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v166 = (((v157 as u64)) as *const u32).read_unaligned();
						v167 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v166);
						(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v170 = (((v157 as u64)) as *const u32).read_unaligned();
						v171 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v170);
						(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v174 = (((v157 as u64)) as *const u32).read_unaligned();
						v175 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v174);
						(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v178 = (((v157 as u64)) as *const u32).read_unaligned();
						v179 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v178);
						(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v182 = (((v157 as u64)) as *const u32).read_unaligned();
						v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v182);
						(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v186 = (((v157 as u64)) as *const u32).read_unaligned();
						v187 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v186);
						(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v190 = (((v157 as u64)) as *const u32).read_unaligned();
						v191 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v190);
						(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v194 = (((v157 as u64)) as *const u32).read_unaligned();
						v195 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v194);
						(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v198 = (((v157 as u64)) as *const u32).read_unaligned();
						v199 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v198);
						(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v202 = (((v157 as u64)) as *const u32).read_unaligned();
						v203 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v202);
						(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v206 = (((v157 as u64)) as *const u32).read_unaligned();
						v207 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v206);
						(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v210 = (((v157 as u64)) as *const u32).read_unaligned();
						v211 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v210);
						(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v214 = (((v157 as u64)) as *const u32).read_unaligned();
						v215 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v214);
						(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v218 = (((v157 as u64)) as *const u32).read_unaligned();
						v219 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v218);
						(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v222 = (((v157 as u64)) as *const u32).read_unaligned();
						v223 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v222);
						(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v226 = (((v157 as u64)) as *const u32).read_unaligned();
						v227 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v226);
						(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v230 = (((v157 as u64)) as *const u32).read_unaligned();
						v231 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v230);
						(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v234 = (((v157 as u64)) as *const u32).read_unaligned();
						v235 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v234);
						(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v238 = (((v157 as u64)) as *const u32).read_unaligned();
						v239 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v238);
						(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v242 = (((v157 as u64)) as *const u32).read_unaligned();
						v243 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v242);
						(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v246 = (((v157 as u64)) as *const u32).read_unaligned();
						v247 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v246);
						(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v250 = (((v157 as u64)) as *const u32).read_unaligned();
						v251 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v250);
						(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v254 = (((v157 as u64)) as *const u32).read_unaligned();
						v255 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v254);
						(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v258 = (((v157 as u64)) as *const u32).read_unaligned();
						v259 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v258);
						(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v262 = (((v157 as u64)) as *const u32).read_unaligned();
						v263 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v262);
						(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v266 = (((v157 as u64)) as *const u32).read_unaligned();
						v267 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v266);
						(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v270 = (((v157 as u64)) as *const u32).read_unaligned();
						v271 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v270);
						(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v274 = (((v157 as u64)) as *const u32).read_unaligned();
						v275 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v274);
						(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v278 = (((v157 as u64)) as *const u32).read_unaligned();
						v279 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v278);
						(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v282 = (((v157 as u64)) as *const u32).read_unaligned();
						v283 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v282);
						(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v286 = (((v157 as u64)) as *const u32).read_unaligned();
						v287 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v286);
						v288 = (((v157 as u64)) as *const u32).read_unaligned();
						v289 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v288);
						v291 = (((v289.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v287, v291);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v295 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v295.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v300 = v112.wrapping_add(20u64);
						v301 = (((v300 as u64)) as *const u32).read_unaligned();
						v302 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v301);
						(((v302.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v305 = (((v300 as u64)) as *const u32).read_unaligned();
						v306 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v305);
						(((v306.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v309 = (((v300 as u64)) as *const u32).read_unaligned();
						v310 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v309);
						(((v310.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v313 = (((v300 as u64)) as *const u32).read_unaligned();
						v314 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v313);
						(((v314.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v317 = (((v300 as u64)) as *const u32).read_unaligned();
						v318 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v317);
						(((v318.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v321 = (((v300 as u64)) as *const u32).read_unaligned();
						v322 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v321);
						(((v322.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v325 = (((v300 as u64)) as *const u32).read_unaligned();
						v326 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v325);
						(((v326.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v329 = (((v300 as u64)) as *const u32).read_unaligned();
						v330 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v329);
						(((v330.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v333 = (((v300 as u64)) as *const u32).read_unaligned();
						v334 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v333);
						(((v334.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v337 = (((v300 as u64)) as *const u32).read_unaligned();
						v338 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v337);
						(((v338.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v341 = (((v300 as u64)) as *const u32).read_unaligned();
						v342 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v341);
						(((v342.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v345 = (((v300 as u64)) as *const u32).read_unaligned();
						v346 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v345);
						(((v346.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v349 = (((v300 as u64)) as *const u32).read_unaligned();
						v350 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v349);
						(((v350.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v353 = (((v300 as u64)) as *const u32).read_unaligned();
						v354 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v353);
						(((v354.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v357 = (((v300 as u64)) as *const u32).read_unaligned();
						v358 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v357);
						(((v358.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v361 = (((v300 as u64)) as *const u32).read_unaligned();
						v362 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v361);
						(((v362.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v365 = (((v300 as u64)) as *const u32).read_unaligned();
						v366 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v365);
						(((v366.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v369 = (((v300 as u64)) as *const u32).read_unaligned();
						v370 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v369);
						(((v370.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v373 = (((v300 as u64)) as *const u32).read_unaligned();
						v374 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v373);
						(((v374.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v377 = (((v300 as u64)) as *const u32).read_unaligned();
						v378 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v377);
						(((v378.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v381 = (((v300 as u64)) as *const u32).read_unaligned();
						v382 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v381);
						(((v382.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v385 = (((v300 as u64)) as *const u32).read_unaligned();
						v386 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v385);
						(((v386.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v389 = (((v300 as u64)) as *const u32).read_unaligned();
						v390 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v389);
						(((v390.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v393 = (((v300 as u64)) as *const u32).read_unaligned();
						v394 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v393);
						(((v394.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v397 = (((v300 as u64)) as *const u32).read_unaligned();
						v398 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v397);
						(((v398.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v401 = (((v300 as u64)) as *const u32).read_unaligned();
						v402 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v401);
						(((v402.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v405 = (((v300 as u64)) as *const u32).read_unaligned();
						v406 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v405);
						(((v406.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v409 = (((v300 as u64)) as *const u32).read_unaligned();
						v410 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v409);
						(((v410.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v413 = (((v300 as u64)) as *const u32).read_unaligned();
						v414 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v413);
						(((v414.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v417 = (((v300 as u64)) as *const u32).read_unaligned();
						v418 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v417);
						(((v418.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v421 = (((v300 as u64)) as *const u32).read_unaligned();
						v422 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v421);
						(((v422.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v425 = (((v300 as u64)) as *const u32).read_unaligned();
						v426 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v425);
						(((v426.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v429 = (((v300 as u64)) as *const u32).read_unaligned();
						v430 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v429);
						v431 = (((v300 as u64)) as *const u32).read_unaligned();
						v432 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v430, v434);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v438 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v438.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v443 = v112.wrapping_add(24u64);
						v444 = (((v443 as u64)) as *const u32).read_unaligned();
						v445 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v444);
						(((v445.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v448 = (((v443 as u64)) as *const u32).read_unaligned();
						v449 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v448);
						(((v449.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v452 = (((v443 as u64)) as *const u32).read_unaligned();
						v453 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v452);
						(((v453.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v456 = (((v443 as u64)) as *const u32).read_unaligned();
						v457 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v456);
						(((v457.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v460 = (((v443 as u64)) as *const u32).read_unaligned();
						v461 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v460);
						(((v461.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v464 = (((v443 as u64)) as *const u32).read_unaligned();
						v465 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v464);
						(((v465.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v468 = (((v443 as u64)) as *const u32).read_unaligned();
						v469 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v468);
						(((v469.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v472 = (((v443 as u64)) as *const u32).read_unaligned();
						v473 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v472);
						(((v473.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v476 = (((v443 as u64)) as *const u32).read_unaligned();
						v477 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v476);
						(((v477.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v480 = (((v443 as u64)) as *const u32).read_unaligned();
						v481 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v480);
						(((v481.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v484 = (((v443 as u64)) as *const u32).read_unaligned();
						v485 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v484);
						(((v485.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v488 = (((v443 as u64)) as *const u32).read_unaligned();
						v489 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v488);
						(((v489.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v492 = (((v443 as u64)) as *const u32).read_unaligned();
						v493 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v492);
						(((v493.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v496 = (((v443 as u64)) as *const u32).read_unaligned();
						v497 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v496);
						(((v497.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v500 = (((v443 as u64)) as *const u32).read_unaligned();
						v501 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v500);
						(((v501.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v504 = (((v443 as u64)) as *const u32).read_unaligned();
						v505 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v504);
						(((v505.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v508 = (((v443 as u64)) as *const u32).read_unaligned();
						v509 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v508);
						(((v509.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v512 = (((v443 as u64)) as *const u32).read_unaligned();
						v513 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v512);
						(((v513.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v516 = (((v443 as u64)) as *const u32).read_unaligned();
						v517 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v516);
						(((v517.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v520 = (((v443 as u64)) as *const u32).read_unaligned();
						v521 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v520);
						(((v521.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v524 = (((v443 as u64)) as *const u32).read_unaligned();
						v525 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v524);
						(((v525.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v528 = (((v443 as u64)) as *const u32).read_unaligned();
						v529 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v528);
						(((v529.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v532 = (((v443 as u64)) as *const u32).read_unaligned();
						v533 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v532);
						(((v533.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v536 = (((v443 as u64)) as *const u32).read_unaligned();
						v537 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v536);
						(((v537.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v540 = (((v443 as u64)) as *const u32).read_unaligned();
						v541 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v540);
						(((v541.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v544 = (((v443 as u64)) as *const u32).read_unaligned();
						v545 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v544);
						(((v545.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v548 = (((v443 as u64)) as *const u32).read_unaligned();
						v549 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v548);
						(((v549.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v552 = (((v443 as u64)) as *const u32).read_unaligned();
						v553 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v552);
						(((v553.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v556 = (((v443 as u64)) as *const u32).read_unaligned();
						v557 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v556);
						(((v557.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v560 = (((v443 as u64)) as *const u32).read_unaligned();
						v561 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v560);
						(((v561.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v564 = (((v443 as u64)) as *const u32).read_unaligned();
						v565 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v564);
						(((v565.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v568 = (((v443 as u64)) as *const u32).read_unaligned();
						v569 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v568);
						(((v569.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v572 = (((v443 as u64)) as *const u32).read_unaligned();
						v573 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v572);
						v574 = (((v443 as u64)) as *const u32).read_unaligned();
						v575 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v574);
						v577 = (((v575.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v573, v577);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v581 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v581.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v586 = v112.wrapping_add(28u64);
						v587 = (((v586 as u64)) as *const u32).read_unaligned();
						v588 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v587);
						(((v588.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v591 = (((v586 as u64)) as *const u32).read_unaligned();
						v592 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v591);
						(((v592.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v595 = (((v586 as u64)) as *const u32).read_unaligned();
						v596 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v595);
						(((v596.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v599 = (((v586 as u64)) as *const u32).read_unaligned();
						v600 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v599);
						(((v600.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v603 = (((v586 as u64)) as *const u32).read_unaligned();
						v604 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v603);
						(((v604.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v607 = (((v586 as u64)) as *const u32).read_unaligned();
						v608 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v607);
						(((v608.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v611 = (((v586 as u64)) as *const u32).read_unaligned();
						v612 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v611);
						(((v612.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v615 = (((v586 as u64)) as *const u32).read_unaligned();
						v616 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v615);
						(((v616.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v619 = (((v586 as u64)) as *const u32).read_unaligned();
						v620 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v619);
						(((v620.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v623 = (((v586 as u64)) as *const u32).read_unaligned();
						v624 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v623);
						(((v624.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v627 = (((v586 as u64)) as *const u32).read_unaligned();
						v628 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v627);
						(((v628.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v631 = (((v586 as u64)) as *const u32).read_unaligned();
						v632 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v631);
						(((v632.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v635 = (((v586 as u64)) as *const u32).read_unaligned();
						v636 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v635);
						(((v636.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v639 = (((v586 as u64)) as *const u32).read_unaligned();
						v640 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v639);
						(((v640.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v643 = (((v586 as u64)) as *const u32).read_unaligned();
						v644 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v643);
						(((v644.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v647 = (((v586 as u64)) as *const u32).read_unaligned();
						v648 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v647);
						(((v648.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v651 = (((v586 as u64)) as *const u32).read_unaligned();
						v652 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v651);
						(((v652.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v655 = (((v586 as u64)) as *const u32).read_unaligned();
						v656 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v655);
						(((v656.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v659 = (((v586 as u64)) as *const u32).read_unaligned();
						v660 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v659);
						(((v660.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v663 = (((v586 as u64)) as *const u32).read_unaligned();
						v664 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v663);
						(((v664.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v667 = (((v586 as u64)) as *const u32).read_unaligned();
						v668 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v667);
						(((v668.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v671 = (((v586 as u64)) as *const u32).read_unaligned();
						v672 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v671);
						(((v672.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v675 = (((v586 as u64)) as *const u32).read_unaligned();
						v676 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v675);
						(((v676.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v679 = (((v586 as u64)) as *const u32).read_unaligned();
						v680 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v679);
						(((v680.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v683 = (((v586 as u64)) as *const u32).read_unaligned();
						v684 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v683);
						(((v684.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v687 = (((v586 as u64)) as *const u32).read_unaligned();
						v688 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v687);
						(((v688.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v691 = (((v586 as u64)) as *const u32).read_unaligned();
						v692 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v691);
						(((v692.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v695 = (((v586 as u64)) as *const u32).read_unaligned();
						v696 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v695);
						(((v696.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v699 = (((v586 as u64)) as *const u32).read_unaligned();
						v700 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v699);
						(((v700.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v703 = (((v586 as u64)) as *const u32).read_unaligned();
						v704 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v703);
						(((v704.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v707 = (((v586 as u64)) as *const u32).read_unaligned();
						v708 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v707);
						(((v708.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v711 = (((v586 as u64)) as *const u32).read_unaligned();
						v712 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v711);
						(((v712.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v715 = (((v586 as u64)) as *const u32).read_unaligned();
						v716 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v715);
						v717 = (((v586 as u64)) as *const u32).read_unaligned();
						v718 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v717);
						v720 = (((v718.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v716, v720);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v724 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v724.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v729 = v112.wrapping_add(32u64);
						v730 = (((v729 as u64)) as *const u32).read_unaligned();
						v731 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v730);
						(((v731.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v734 = (((v729 as u64)) as *const u32).read_unaligned();
						v735 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v734);
						(((v735.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v738 = (((v729 as u64)) as *const u32).read_unaligned();
						v739 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v738);
						(((v739.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v742 = (((v729 as u64)) as *const u32).read_unaligned();
						v743 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v742);
						(((v743.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v746 = (((v729 as u64)) as *const u32).read_unaligned();
						v747 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v746);
						(((v747.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v750 = (((v729 as u64)) as *const u32).read_unaligned();
						v751 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v750);
						(((v751.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v754 = (((v729 as u64)) as *const u32).read_unaligned();
						v755 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v754);
						(((v755.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v758 = (((v729 as u64)) as *const u32).read_unaligned();
						v759 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v758);
						(((v759.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v762 = (((v729 as u64)) as *const u32).read_unaligned();
						v763 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v762);
						(((v763.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v766 = (((v729 as u64)) as *const u32).read_unaligned();
						v767 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v766);
						(((v767.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v770 = (((v729 as u64)) as *const u32).read_unaligned();
						v771 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v770);
						(((v771.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v774 = (((v729 as u64)) as *const u32).read_unaligned();
						v775 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v774);
						(((v775.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v778 = (((v729 as u64)) as *const u32).read_unaligned();
						v779 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v778);
						(((v779.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v782 = (((v729 as u64)) as *const u32).read_unaligned();
						v783 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v782);
						(((v783.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v786 = (((v729 as u64)) as *const u32).read_unaligned();
						v787 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v786);
						(((v787.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v790 = (((v729 as u64)) as *const u32).read_unaligned();
						v791 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v790);
						(((v791.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v794 = (((v729 as u64)) as *const u32).read_unaligned();
						v795 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v794);
						(((v795.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v798 = (((v729 as u64)) as *const u32).read_unaligned();
						v799 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v798);
						(((v799.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v802 = (((v729 as u64)) as *const u32).read_unaligned();
						v803 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v802);
						(((v803.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v806 = (((v729 as u64)) as *const u32).read_unaligned();
						v807 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v806);
						(((v807.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v810 = (((v729 as u64)) as *const u32).read_unaligned();
						v811 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v810);
						(((v811.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v814 = (((v729 as u64)) as *const u32).read_unaligned();
						v815 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v814);
						(((v815.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v818 = (((v729 as u64)) as *const u32).read_unaligned();
						v819 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v818);
						(((v819.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v822 = (((v729 as u64)) as *const u32).read_unaligned();
						v823 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v822);
						(((v823.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v826 = (((v729 as u64)) as *const u32).read_unaligned();
						v827 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v826);
						(((v827.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v830 = (((v729 as u64)) as *const u32).read_unaligned();
						v831 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v830);
						(((v831.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v834 = (((v729 as u64)) as *const u32).read_unaligned();
						v835 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v834);
						(((v835.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v838 = (((v729 as u64)) as *const u32).read_unaligned();
						v839 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v838);
						(((v839.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v842 = (((v729 as u64)) as *const u32).read_unaligned();
						v843 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v842);
						(((v843.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v846 = (((v729 as u64)) as *const u32).read_unaligned();
						v847 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v846);
						(((v847.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v850 = (((v729 as u64)) as *const u32).read_unaligned();
						v851 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v850);
						(((v851.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v854 = (((v729 as u64)) as *const u32).read_unaligned();
						v855 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v854);
						(((v855.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v858 = (((v729 as u64)) as *const u32).read_unaligned();
						v859 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v858);
						v860 = (((v729 as u64)) as *const u32).read_unaligned();
						v861 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v860);
						v863 = (((v861.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v859, v863);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v867 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v867.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v872 = v112.wrapping_add(36u64);
						v873 = (((v872 as u64)) as *const u32).read_unaligned();
						v874 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v873);
						(((v874.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v877 = (((v872 as u64)) as *const u32).read_unaligned();
						v878 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v877);
						(((v878.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v881 = (((v872 as u64)) as *const u32).read_unaligned();
						v882 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v881);
						(((v882.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v885 = (((v872 as u64)) as *const u32).read_unaligned();
						v886 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v885);
						(((v886.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v889 = (((v872 as u64)) as *const u32).read_unaligned();
						v890 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v889);
						(((v890.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v893 = (((v872 as u64)) as *const u32).read_unaligned();
						v894 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v893);
						(((v894.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v897 = (((v872 as u64)) as *const u32).read_unaligned();
						v898 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v897);
						(((v898.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v901 = (((v872 as u64)) as *const u32).read_unaligned();
						v902 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v901);
						(((v902.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v905 = (((v872 as u64)) as *const u32).read_unaligned();
						v906 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v905);
						(((v906.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v909 = (((v872 as u64)) as *const u32).read_unaligned();
						v910 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v909);
						(((v910.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v913 = (((v872 as u64)) as *const u32).read_unaligned();
						v914 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v913);
						(((v914.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v917 = (((v872 as u64)) as *const u32).read_unaligned();
						v918 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v917);
						(((v918.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v921 = (((v872 as u64)) as *const u32).read_unaligned();
						v922 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v921);
						(((v922.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v925 = (((v872 as u64)) as *const u32).read_unaligned();
						v926 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v925);
						(((v926.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v929 = (((v872 as u64)) as *const u32).read_unaligned();
						v930 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v929);
						(((v930.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v933 = (((v872 as u64)) as *const u32).read_unaligned();
						v934 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v933);
						(((v934.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v937 = (((v872 as u64)) as *const u32).read_unaligned();
						v938 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v937);
						(((v938.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v941 = (((v872 as u64)) as *const u32).read_unaligned();
						v942 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v941);
						(((v942.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v945 = (((v872 as u64)) as *const u32).read_unaligned();
						v946 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v945);
						(((v946.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v949 = (((v872 as u64)) as *const u32).read_unaligned();
						v950 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v949);
						(((v950.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v953 = (((v872 as u64)) as *const u32).read_unaligned();
						v954 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v953);
						(((v954.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v957 = (((v872 as u64)) as *const u32).read_unaligned();
						v958 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v957);
						(((v958.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v961 = (((v872 as u64)) as *const u32).read_unaligned();
						v962 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v961);
						(((v962.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v965 = (((v872 as u64)) as *const u32).read_unaligned();
						v966 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v965);
						(((v966.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v969 = (((v872 as u64)) as *const u32).read_unaligned();
						v970 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v969);
						(((v970.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v973 = (((v872 as u64)) as *const u32).read_unaligned();
						v974 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v973);
						(((v974.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v977 = (((v872 as u64)) as *const u32).read_unaligned();
						v978 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v977);
						(((v978.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v981 = (((v872 as u64)) as *const u32).read_unaligned();
						v982 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v981);
						(((v982.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v985 = (((v872 as u64)) as *const u32).read_unaligned();
						v986 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v985);
						(((v986.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v989 = (((v872 as u64)) as *const u32).read_unaligned();
						v990 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v989);
						(((v990.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v993 = (((v872 as u64)) as *const u32).read_unaligned();
						v994 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v993);
						(((v994.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v997 = (((v872 as u64)) as *const u32).read_unaligned();
						v998 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v997);
						(((v998.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1001 = (((v872 as u64)) as *const u32).read_unaligned();
						v1002 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1001);
						v1003 = (((v872 as u64)) as *const u32).read_unaligned();
						v1004 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v1003);
						v1006 = (((v1004.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v1002, v1006);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1010 = (((v150 as u64)) as *const u32).read_unaligned();
					if ((((v1010.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1015 = v112.wrapping_add(40u64);
						v1016 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1017 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1016);
						(((v1017.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1020 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1021 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1020);
						(((v1021.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1024 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1025 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1024);
						(((v1025.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1028 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1029 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1028);
						(((v1029.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1032 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1033 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1032);
						(((v1033.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1036 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1037 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1036);
						(((v1037.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1040 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1041 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1040);
						(((v1041.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1044 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1045 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1044);
						(((v1045.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1048 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1049 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1048);
						(((v1049.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1052 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1053 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1052);
						(((v1053.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1056 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1057 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1056);
						(((v1057.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1060 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1061 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1060);
						(((v1061.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1064 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1065 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1064);
						(((v1065.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1068 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1069 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1068);
						(((v1069.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1072 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1073 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1072);
						(((v1073.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1076 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1077 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1076);
						(((v1077.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1080 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1081 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1080);
						(((v1081.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1084 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1085 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1084);
						(((v1085.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1088 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1089 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1088);
						(((v1089.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1092 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1093 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1092);
						(((v1093.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1096 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1097 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1096);
						(((v1097.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1100 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1101 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1100);
						(((v1101.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1104 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1105 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1104);
						(((v1105.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1108 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1109 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1108);
						(((v1109.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1112 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1113 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1112);
						(((v1113.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1116 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1117 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1116);
						(((v1117.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1120 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1121 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1120);
						(((v1121.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1124 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1125 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1124);
						(((v1125.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1128 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1129 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1128);
						(((v1129.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1132 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1133 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1132);
						(((v1133.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1136 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1137 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1136);
						(((v1137.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1140 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1141 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1140);
						(((v1141.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1144 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1145 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1144);
						v1146 = (((v1015 as u64)) as *const u32).read_unaligned();
						v1147 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v1146);
						v1149 = (((v1147.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v1145, v1149);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1153 = (((v150 as u64)) as *const u32).read_unaligned();
				if ((((v1153.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1158 = v112.wrapping_add(44u64);
					v1159 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1160 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1159);
					(((v1160.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1163 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1164 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1163);
					(((v1164.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1167 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1168 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1167);
					(((v1168.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1171 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1172 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1171);
					(((v1172.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1175 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1176 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1175);
					(((v1176.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1179 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1180 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1179);
					(((v1180.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1183 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1184 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1183);
					(((v1184.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1187 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1188 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1187);
					(((v1188.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1191 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1192 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1191);
					(((v1192.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1195 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1196 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1195);
					(((v1196.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1199 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1200 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1199);
					(((v1200.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1203 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1204 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1203);
					(((v1204.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1207 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1208 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1207);
					(((v1208.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1211 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1212 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1211);
					(((v1212.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1215 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1216 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1215);
					(((v1216.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1219 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1220 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1219);
					(((v1220.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1223 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1224 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1223);
					(((v1224.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1227 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1228 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1227);
					(((v1228.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1231 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1232 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1231);
					(((v1232.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1235 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1236 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1235);
					(((v1236.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1239 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1240 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1239);
					(((v1240.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1243 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1244 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1243);
					(((v1244.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1247 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1248 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1247);
					(((v1248.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1251 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1252 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1251);
					(((v1252.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1255 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1256 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1255);
					(((v1256.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1259 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1260 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1259);
					(((v1260.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1263 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1264 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1263);
					(((v1264.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1267 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1268 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1267);
					(((v1268.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1271 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1272 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1271);
					(((v1272.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1275 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1276 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1275);
					(((v1276.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1279 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1280 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1279);
					(((v1280.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1283 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1284 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1283);
					(((v1284.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1287 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1288 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v147[0], v147[1], v96, v1287);
					v1289 = (((v1158 as u64)) as *const u32).read_unaligned();
					v1290 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v147[0], v147[1], v103, v1289);
					v1292 = (((v1290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					idd47ee0b2a488460(cx, fp.wrapping_add(20480), v147[0], v147[1], v1288, v1292);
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

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe extern "C" fn i9d08a2749b2550ec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn i9d194d100fca7650(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iabb484080b4572cd(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5793ec6c16195f48(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

