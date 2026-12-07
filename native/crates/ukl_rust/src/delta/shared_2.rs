//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `layer_of`, called.
pub(super) unsafe extern "C" fn i03f375d68c48174a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v16: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = ifb64803d849ff25c(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, a1);
	v38 = i8de33ad058794304(cx, fp.wrapping_add(11264), v16[0], v16[1], a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = ia35c8a9f7b045f6d(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = i00cb61208b9ae335(cx, fp.wrapping_add(11264), v16[0], v16[1], v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `phase_ranges`, called.
pub(super) unsafe extern "C" fn i03f6a07e8b7e96c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: i64;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v128: u32;
	v3 = k;
	v19 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v3, 288);
	(v22, v23, v24, v25) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v37 = add64(v19, splat64(12u64 as u64));
				v39 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v40 = add64(v37, v39);
				v41 = lda_u32(v40, v22);
				v43 = cge_r(v23, v41);
				v44 = and_r(v22, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v40, v44);
					v51 = lda_u32(add64(add64(v19, splat64(24u64 as u64)), v39), v44);
					v54 = bsl_r(v44, add_r(v25, mul_r(v48, v51)), v25);
					v55 = lda_u32(v40, v44);
					v57 = bsl_r(v44, sub_r(v23, v55), v23);
					v59 = bsl_r(v44, add_r(v24, splat(1u32 as u32)), v24);
					(v22, v23, v24, v25) = (v44, v57, v59, v54);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = add64(v19, splat64(24u64 as u64));
		v30 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v31 = add64(v28, v30);
		v32 = lda_u32(v31, v3);
		v34 = add_r(v25, mul_r(v23, v32));
		v35 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v62, v63, v64, v65) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v35 as u64));
		'l7: loop {
			'b12: {
				v66 = any(&v62);
				if v66 {
					v93 = lda_u32(v31, v62);
					v95 = clt_r(splat(v63 as u32), v93);
					v96 = and_r(v62, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(a1, v96);
						v101 = add64(a1, splat64(16u64 as u64));
						v102 = lda_u32(v101, v96);
						v104 = mul_r(splat(16u32 as u32), add_r(v34, splat(v63 as u32)));
						v108 = lda_u64(add64(v100, cat_w(add_r(v102, v104), R([vdupq_n_u32(0); 2]))), v96);
						v109 = lda_u64(a1, v96);
						v110 = lda_u32(v101, v96);
						v115 = lda_u64(add64(v109, cat_w(add_r(add_r(v110, v104), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
						v117 = lt64s(v108, v64);
						v118 = bic_r(v96, v117);
						v120 = bsl_w(v96, bsl_w(v118, v64, v108), v64);
						v122 = lt64s(v65, v115);
						v123 = bic_r(v96, v122);
						v125 = bsl_w(v96, bsl_w(v123, v65, v115), v65);
						if v97 {
							v128 = v63.wrapping_add(1u32);
							(v62, v63, v64, v65) = (v96, v128, v120, v125);
							continue 'l7;
						} else {
							(v68, v69) = (v120, v125);
							break 'b12;
						}
					} else {
						(v68, v69) = (v64, v65);
						break 'b12;
					}
				} else {
					(v68, v69) = (v64, v65);
					break 'b12;
				}
			}
			v71 = lda_u32_o(add64(v19, v30), v3);
			v72 = add_r(v71, splat(120u32 as u32));
			v75 = cat_w(and_r(v72, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v78 = lda_u32_o(add64(a0, cat_w(v72, R([vdupq_n_u32(0); 2]))), v3);
			v82 = lo::<2, 4>(add64(v75, mul64(sx64(v78), splat64((8i64 as i64) as u64))));
			v84 = add_r(v82, mul_r(splat(16u32 as u32), v23));
			sta_u64_o(add64(a0, cat_w(v84, R([vdupq_n_u32(0); 2]))), v3, v68);
			sta_u64_o(add64(a0, cat_w(add_r(v84, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3, v69);
			return ;
		}
	}
}

/// `ukl_ld_window`, called.
pub(super) unsafe extern "C" fn i040c67dcd782602c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe extern "C" fn i0431ce63abcd48a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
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
	v27 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `ch_part_counted`, called.
pub(super) unsafe extern "C" fn i043bf9b0dd7d9011(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v26: bool;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v36: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v10 = i4c8e0b4bb442d705(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1);
		v14 = (((a0.wrapping_add(((v10.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = ((v14 & 234881024u32)).wrapping_shr(25u32 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (v20 == 3u32);
		if v21 {
			v26 = v21;
			break 'b3;
		} else {
			v24 = (v20 == 5u32);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v16 == 3u32);
			v31 = v29;
			break 'b6;
		}
	}
	'b9: {
		if v31 {
			v36 = v31;
			break 'b9;
		} else {
			v34 = (v16 == 4u32);
			v36 = v34;
			break 'b9;
		}
	}
	return v36;
}

/// `rr_view`, called.
pub(super) unsafe extern "C" fn i044155c26c03d0cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v25: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: u32;
	let mut v70: bool;
	let mut v86: u32;
	let mut v72: u32;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v199: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v245: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v251: R<4>;
	let mut v253: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v263: R<4>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v270: bool;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v274: u32;
	let mut v282: u32;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v286: R<4>;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v304: u32;
	let mut v327: R<4>;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	v25 = k;
	v51 = (l64(a0)[first(&v25) & 7] as u64);
	v53 = eq64(a0, splat64(v51 as u64));
	v54 = bic_r(v25, v53);
	v55 = (l64(a2)[first(&v25) & 7] as u64);
	v57 = eq64(a2, splat64(v55 as u64));
	v58 = bic_r(v25, v57);
	v59 = orr_r(v54, v58);
	v60 = any(&v59);
	if v60 {
		v65 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v65 as u64)).wrapping_mul(4u64)) as u64)), v25, splat(0u32 as u32));
				v70 = any(&v25);
				if v70 {
					v86 = v65.wrapping_add(1u32);
					if v70 {
						if ((v86 < 35u32)) {
							v65 = v86;
							continue 'l3;
						} else {
							v72 = v86;
							break 'b8;
						}
					} else {
						v72 = v86;
						break 'b8;
					}
				} else {
					v72 = v65;
					break 'b8;
				}
			}
			v73 = add64(a2, splat64(136u64 as u64));
			v75 = lt64(splat64(4294967295u64 as u64), a1);
			v76 = bic_r(v25, v75);
			sta_u32(v73, v25, (lo::<2, 4>(bsl_w(v76, a1, splat64(4294967295u64 as u64)))));
			v81 = lt64(a1, splat64(128u64 as u64));
			v82 = and_r(v25, v81);
			v83 = bic_r(v25, v82);
			v84 = any(&v83);
			if v84 {
				'b15: {
					v94 = add64(a2, splat64(4u64 as u64));
					v96 = lda_u32(add64(a0, splat64(24u64 as u64)), v83);
					sta_u32(v94, v83, v96);
					sta_u32(add64(a2, splat64(76u64 as u64)), v83, splat(255u32 as u32));
					sta_u32(add64(a2, splat64(80u64 as u64)), v83, splat(14641u32 as u32));
					v102 = add64(a2, splat64(92u64 as u64));
					v104 = lda_u32(add64(a0, splat64(16u64 as u64)), v83);
					sta_u32(v102, v83, v104);
					v106 = add64(a2, splat64(100u64 as u64));
					v108 = lda_u32(add64(a0, splat64(12u64 as u64)), v83);
					sta_u32(v106, v83, add_r(v108, splat(1u32 as u32)));
					v112 = lda_u32(add64(a0, splat64(0u64 as u64)), v83);
					v113 = ceq_r(v112, splat(1414548820u32 as u32));
					v114 = v113;
					v115 = and_r(v83, v114);
					v116 = any(&v115);
					if v116 {
						v120 = lda_u32(add64(a0, splat64(4u64 as u64)), v115);
						v122 = bsl_r(v115, ceq_r(v120, splat(927092801u32 as u32)), v113);
						v125 = v122;
						break 'b15;
					} else {
						v125 = v113;
						break 'b15;
					}
				}
				'b20: {
					v126 = v125;
					v127 = and_r(v83, v126);
					v128 = bic_r(v83, v126);
					v129 = any(&v127);
					if v129 {
						v132 = lda_u32(add64(a0, splat64(60u64 as u64)), v127);
						v133 = ceq_r(v132, splat(1u32 as u32));
						v134 = and_r(v133, splat(1));
						sta_u32(add64(a2, splat64(12u64 as u64)), v127, splat(17u32 as u32));
						v137 = add64(a2, splat64(20u64 as u64));
						v139 = lda_u32(add64(a0, splat64(32u64 as u64)), v127);
						sta_u32(v137, v127, v139);
						v141 = add64(a2, splat64(24u64 as u64));
						v143 = lda_u32(add64(a0, splat64(36u64 as u64)), v127);
						sta_u32(v141, v127, v143);
						v145 = add64(a2, splat64(28u64 as u64));
						v147 = lda_u32(add64(a0, splat64(56u64 as u64)), v127);
						sta_u32(v145, v127, v147);
						sta_u32(add64(a2, splat64(32u64 as u64)), v127, v134);
						v151 = add64(a2, splat64(36u64 as u64));
						v153 = lda_u32(add64(a0, splat64(64u64 as u64)), v127);
						sta_u32(v151, v127, v153);
						v155 = add64(a2, splat64(40u64 as u64));
						v156 = v133;
						v157 = bic_r(v127, v156);
						sta_u32(v155, v127, bsl_r(v157, splat(15u32 as u32), splat(12u32 as u32)));
						v160 = add64(a2, splat64(44u64 as u64));
						sta_u32(v160, v127, bsl_r(v157, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
						v163 = add64(a2, splat64(96u64 as u64));
						v165 = lda_u32(add64(a0, splat64(40u64 as u64)), v127);
						sta_u32(v163, v127, v165);
						v168 = lda_u32(add64(a0, splat64(48u64 as u64)), v127);
						v169 = bsl_r(v127, v168, splat(v72 as u32));
						v170 = lda_u32(v137, v127);
						v171 = cgt_r(v170, v169);
						v172 = v171;
						v173 = bic_r(v127, v172);
						v174 = lda_u32(v141, v173);
						v176 = orr_r(v171, cgt_r(v174, v169));
						v177 = v176;
						v178 = bic_r(v127, v177);
						v179 = lda_u32(v145, v178);
						v181 = orr_r(v176, cgt_r(v179, v169));
						v182 = v181;
						v183 = bic_r(v127, v182);
						v184 = lda_u32(v151, v183);
						v186 = orr_r(v181, cgt_r(v184, v169));
						v187 = v186;
						v188 = bic_r(v127, v187);
						v189 = lda_u32(v163, v188);
						v192 = orr_r(v186, cgt_r(v189, v169));
						v193 = and_r(v127, v192);
						v194 = any(&v193);
						if v194 {
							sta_u32(v94, v193, splat(0u32 as u32));
							v202 = orr_r(v82, v193);
							(v197, v198) = (v202, v169);
							break 'b20;
						} else {
							(v197, v198) = (v82, v169);
							break 'b20;
						}
					} else {
						(v197, v198) = (v82, splat(v72 as u32));
						break 'b20;
					}
				}
				'b25: {
					v199 = any(&v128);
					if v199 {
						'b27: {
							v206 = lda_u8(add64(a0, splat64(36u64 as u64)), v128);
							v207 = v206;
							v209 = lda_u8(add64(a0, splat64(37u64 as u64)), v128);
							v210 = v209;
							v212 = lda_u8(add64(a0, splat64(38u64 as u64)), v128);
							v213 = v212;
							v215 = orr_r(v207, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v210.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							v217 = orr_r(v215, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v213.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							v219 = lda_u8(add64(a0, splat64(10u64 as u64)), v128);
							v222 = orr_r(v217, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v219.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							if v199 {
								(v229, v230, v231) = (v128, 0u32, v222);
								'l26: loop {
									v235 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v230) as u64)) as u64)), v229);
									v236 = v235;
									v238 = 16u32.wrapping_add(4u32.wrapping_mul(v230));
									v241 = bsl_r(v229, orr_r(v231, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v236.0[r], vdupq_n_s32((((v238 as u32) % 32) as i32))); r += 1; } R(_o) })), v231);
									v242 = bic_r(v229, v197);
									v243 = any(&v242);
									if v243 {
										v274 = v230.wrapping_add(1u32);
										if v243 {
											if ((v274 < 4u32)) {
												(v229, v230, v231) = (v242, v274, v241);
												continue 'l26;
											} else {
												v245 = v241;
												break 'b27;
											}
										} else {
											v245 = v241;
											break 'b27;
										}
									} else {
										v245 = v241;
										break 'b27;
									}
								}
							} else {
								v245 = v222;
								break 'b27;
							}
						}
						'b39: {
							v246 = bic_r(v128, v197);
							sta_u32(add64(a2, splat64(12u64 as u64)), v246, splat(16u32 as u32));
							sta_u32(add64(a2, splat64(16u64 as u64)), v246, v245);
							v251 = add64(a2, splat64(20u64 as u64));
							v253 = lda_u32(add64(a0, splat64(44u64 as u64)), v246);
							sta_u32(v251, v246, v253);
							sta_u32(add64(a2, splat64(24u64 as u64)), v246, splat(1u32 as u32));
							v257 = add64(a2, splat64(28u64 as u64));
							v258 = add_r(splat(1u32 as u32), v207);
							sta_u32(v257, v246, v258);
							v260 = add64(a2, splat64(32u64 as u64));
							v261 = add_r(v258, v210);
							sta_u32(v260, v246, v261);
							v263 = add64(a2, splat64(36u64 as u64));
							sta_u32(v263, v246, add_r(v261, v213));
							v266 = add64(a2, splat64(40u64 as u64));
							v268 = lda_u32(add64(a0, splat64(40u64 as u64)), v246);
							sta_u32(v266, v246, v268);
							v270 = any(&v246);
							if v270 {
								v282 = 0u32;
								'l38: loop {
									v286 = add64(a2, splat64((((11u32.wrapping_add(v282) as u64)).wrapping_mul(4u64)) as u64));
									v291 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v282)) as u64)) as u64)), v246);
									sta_u32(v286, v246, v291);
									if v270 {
										v304 = v282.wrapping_add(1u32);
										if v270 {
											if ((v304 < 8u32)) {
												v282 = v304;
												continue 'l38;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
							} else {
								break 'b39;
							}
						}
						v294 = add64(a2, splat64(96u64 as u64));
						v296 = lda_u32(add64(a0, splat64(80u64 as u64)), v246);
						sta_u32(v294, v246, v296);
						v299 = lda_u32(add64(a0, splat64(84u64 as u64)), v246);
						v300 = bsl_r(v246, v299, v198);
						v225 = v300;
						break 'b25;
					} else {
						v225 = v198;
						break 'b25;
					}
				}
				v226 = bic_r(v83, v197);
				v227 = any(&v226);
				if v227 {
					'b40: {
						v312 = cat_w(v225, R([vdupq_n_u32(0); 2]));
						v314 = lt64(a1, v312);
						v315 = and_r(v226, v314);
						v316 = any(&v315);
						if v316 {
							sta_u32(v94, v315, splat(0u32 as u32));
							v320 = orr_r(v197, v315);
							v323 = v320;
							break 'b40;
						} else {
							v323 = v197;
							break 'b40;
						}
					}
					v324 = bic_r(v226, v323);
					v325 = any(&v324);
					if v325 {
						v327 = add64(v312, splat64(7u64 as u64));
						v329 = and_r(v327, splat64(((!7u64)) as u64));
						v330 = add64(a2, splat64(120u64 as u64));
						v331 = lt64(v312, a1);
						v334 = and_r(v331, ge64(splat64(4294967295u64 as u64), v329));
						v335 = bic_r(v324, v334);
						sta_u32(v330, v324, bsl_r(v335, splat(0u32 as u32), (lo::<2, 4>(v329))));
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
		}
	} else {
		i85a76a758876f7a7(cx, fp.wrapping_add(0), v25[0], v25[1], v51, a1[0], a1[1], a1[2], a1[3], v55);
		return ;
	}
}

/// `layer_part_rows`, called.
pub(super) unsafe extern "C" fn i04e0cbf1cd034a61(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v77: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((fp as u64).wrapping_add(2816), 4);
		zrow((fp as u64).wrapping_add(2816), &v1, 8);
		{ let v = splat(v15 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v27 = fla((fp as u64).wrapping_add(2944), 4);
		{ let v = splat(v17 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = i3c83927340a2a404(cx, fp.wrapping_add(4608), v1[0], v1[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = v43; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v40, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v45 = fla((fp as u64).wrapping_add(4096), 4);
						cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = (v15 as u64);
					v54 = idfe3e20cc9cdb634(cx, fp.wrapping_add(6144), v50[0], v50[1], v23, 0u32, v37[0], v37[1], 4u32, 0u64);
					v58 = add64(splat64(v53 as u64), cat_w((lo::<2, 4>(v54)), R([vdupq_n_u32(0); 2])));
					v59 = idfe3e20cc9cdb634(cx, fp.wrapping_add(6144), v50[0], v50[1], v23, 0u32, v37[0], v37[1], 2u32, 0u64);
					v63 = add64(v58, cat_w((lo::<2, 4>(v59)), R([vdupq_n_u32(0); 2])));
					v64 = (v17 as u64);
					v66 = lt64(splat64(v64 as u64), v58);
					v67 = and_r(v50, v66);
					v68 = bsl_w(v67, splat64(v64 as u64), v58);
					v70 = lt64(splat64(v64 as u64), v63);
					v71 = and_r(v50, v70);
					v72 = bsl_w(v71, splat64(v64 as u64), v63);
					{ let v = (lo::<2, 4>(v68)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v50, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = (lo::<2, 4>(v72)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v50, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v77 = fla((fp as u64).wrapping_add(4096), 4);
					cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((fp as u64).wrapping_add(4096), 4);
	cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `po_price`, called.
pub(super) unsafe extern "C" fn i04fd6d2fcd427a8d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v326: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v320: u64;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v321: u64;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v71: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v101: u64;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v322: u64;
	let mut v113: R<4>;
	let mut v323: u64;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v324: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v209: u64;
	let mut v199: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v330: u64;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v243: R<2>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v331: u64;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<4>;
	let mut v276: R<2>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v297: R<4>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	'b3: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u64;
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a1 as u64)) as *const u64).read_unaligned();
		v32 = fla((fp as u64).wrapping_add(11520), 4);
		v326 = (fp as u64).wrapping_add(11520);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v34 = fla((fp as u64).wrapping_add(11776), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v36 = fla((fp as u64).wrapping_add(12032), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v38 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v40 = fla((fp as u64).wrapping_add(12544), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v42 = fla((fp as u64).wrapping_add(12800), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v44 = fla((fp as u64).wrapping_add(12928), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = i7ae89d000f8c4ab4(cx, fp.wrapping_add(19456), v4[0], v4[1], a0, a1, a2);
		v47 = fla((fp as u64).wrapping_add(13312), 4);
		v320 = (fp as u64).wrapping_add(13312);
		v48 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(a2 as u32); id8841b4941c8b088(cx, fp.wrapping_add(19456), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], a3[0], a3[1], a3[2], a3[3], v320) };
		v49 = fla((fp as u64).wrapping_add(14080), 4);
		v321 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v51 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(a2 as u32); i5d178ee7673e3d0d(cx, fp.wrapping_add(19456), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], a3[0], a3[1], a3[2], a3[3], v321) };
		v52 = v30.wrapping_add(1448u32);
		v56 = v28.wrapping_add(((v52.wrapping_add(4u32.wrapping_mul(a2)) as u64)));
		v57 = (((v56 as u64)) as *const u32).read_unaligned();
		v58 = ceq_r(splat(v57 as u32), v48);
		v59 = (((v56 as u64)) as *const u32).read_unaligned();
		v61 = cne_r(v51, splat(4294967295u32 as u32));
		v62 = bic_r(v4, v61);
		v65 = ceq_r(splat(v59 as u32), orr_r(v48, bsl_r(v62, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v66 = v30.wrapping_add(936u32);
		v71 = (((v28.wrapping_add(((v66.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v72 = i1946ff060328f4d3(cx, fp.wrapping_add(19456), v4[0], v4[1], a0, a1, a2);
		v73 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
		v74 = v73;
		v75 = and_r(v4, v74);
		v76 = any(&v75);
		if v76 {
			v78 = i602621fea4989c7f(cx, fp.wrapping_add(19456), v75[0], v75[1], a0, a1, a2);
			v79 = id352736a5760e888(cx, fp.wrapping_add(19456), v75[0], v75[1], v31, v78[0], v78[1], v78[2], v78[3]);
			v80 = bsl_r(v75, v79, v73);
			v83 = v80;
			break 'b3;
		} else {
			v83 = v73;
			break 'b3;
		}
	}
	'b8: {
		v84 = v83;
		v85 = and_r(v4, v84);
		v86 = any(&v85);
		if v86 {
			'b9: {
				{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v89 = v58;
				v90 = and_r(v85, v89);
				v91 = bic_r(v85, v89);
				if ((v71 < 65536u64)) {
					v101 = v71;
					break 'b9;
				} else {
					v101 = 65536u64;
					break 'b9;
				}
			}
			{ let v: R<4> = bsl_w(v91, splat64(65536u64 as u64), splat64(v101 as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v91, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v107 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			{ let v: R<4> = v107; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v109 = fla((fp as u64).wrapping_add(17920), 4);
			cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v85, 48);
			v95 = v85;
			break 'b8;
		} else {
			v95 = v15;
			break 'b8;
		}
	}
	v96 = bic_r(v4, v95);
	v97 = any(&v96);
	if v97 {
		'b14: {
			v112 = fla((fp as u64).wrapping_add(15360), 4);
			v322 = (fp as u64).wrapping_add(15360);
			v113 = fla((fp as u64).wrapping_add(15616), 4);
			v323 = (fp as u64).wrapping_add(15616);
			v114 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(a2 as u32); i6c55a5a6921dad11(cx, fp.wrapping_add(19456), v96[0], v96[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v322, v323) };
			v115 = ceq_r(v114, splat(4294967295u32 as u32));
			v116 = v115;
			v117 = and_r(v96, v116);
			v118 = any(&v117);
			if v118 {
				v121 = ib7e62d05201a3a40(cx, fp.wrapping_add(19456), v117[0], v117[1], a0, a1, a2);
				v122 = i7ae89d000f8c4ab4(cx, fp.wrapping_add(19456), v117[0], v117[1], a0, a1, a2);
				v123 = i89c520f2b19b165a(cx, fp.wrapping_add(19456), v117[0], v117[1], v31, v121[0], v121[1], v121[2], v121[3], v122[0], v122[1]);
				v125 = bsl_r(v117, cne_r(v123, splat(4294967295u32 as u32)), v115);
				v128 = v125;
				break 'b14;
			} else {
				v128 = v115;
				break 'b14;
			}
		}
		v129 = v128;
		v130 = and_r(v96, v129);
		v131 = fla((fp as u64).wrapping_add(17920), 4);
		cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v130, 48);
		v133 = orr_r(v95, v130);
		v134 = bic_r(v96, v133);
		v135 = any(&v134);
		if v135 {
			'b19: {
				v137 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v139 = cne_r(v137, splat(4294967295u32 as u32));
				v140 = and_r(v134, v139);
				v141 = bic_r(v134, v139);
				v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v143 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v144 = bsl_r(v141, v143, v142);
				v145 = fla((fp as u64).wrapping_add(13568), 4);
				v324 = (fp as u64).wrapping_add(13568);
				v146 = i1e3e3ceafd9b5f29(cx, fp.wrapping_add(19456), v134[0], v134[1], v46[0], v46[1], v48[0], v48[1], v324);
				{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v134, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v148 = id88833ca18350664(cx, fp.wrapping_add(19456), v134[0], v134[1], a0, v144[0], v144[1], 0u64, 0u32);
				{ let v: R<4> = v148; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v134, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v134, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v150 = and_r(v134, v61);
				v151 = bic_r(v134, v61);
				v152 = any(&v150);
				if v152 {
					v155 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v156 = cat_w(v155, R([vdupq_n_u32(0); 2]));
					v157 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v161 = orr_r(v146, shlv64(v156, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v157), R([vdupq_n_u32(0); 2]))), splat(63))));
					v162 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v163 = add_r(v162, splat(1u32 as u32));
					v164 = add64(v32, splat64(1024u64 as u64));
					v165 = { let c0: R<4> = splat64(a0 as u64); i8fbceb7b26d1d37a(cx, fp.wrapping_add(19456), v150[0], v150[1], c0[0], c0[1], c0[2], c0[3], v144[0], v144[1], v161[0], v161[1], v161[2], v161[3], v163[0], v163[1], v326.wrapping_add(1024u64)) };
					v168 = v165;
					break 'b19;
				} else {
					v168 = splat64(v20 as u64);
					break 'b19;
				}
			}
			'b22: {
				v169 = any(&v151);
				if v169 {
					v171 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v172 = add64(v32, splat64(1024u64 as u64));
					v173 = { let c0: R<4> = splat64(a0 as u64); i8fbceb7b26d1d37a(cx, fp.wrapping_add(19456), v151[0], v151[1], c0[0], c0[1], c0[2], c0[3], v144[0], v144[1], v146[0], v146[1], v146[2], v146[3], v171[0], v171[1], v326.wrapping_add(1024u64)) };
					v174 = bsl_w(v151, v173, v168);
					v177 = v174;
					break 'b22;
				} else {
					v177 = v168;
					break 'b22;
				}
			}
			'b27: {
				{ let v: R<4> = v177; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v134, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v134, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v179 = i1946ff060328f4d3(cx, fp.wrapping_add(19456), v134[0], v134[1], a0, a1, a2);
				v181 = ceq_r(v179, R([vdupq_n_u32(0); 2]));
				v182 = and_r(v134, v181);
				v183 = any(&v182);
				if v183 {
					'b30: {
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v182, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v182, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v182, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v187 = v58;
						v188 = and_r(v182, v187);
						v189 = any(&v188);
						if v189 {
							'b33: {
								if ((v71 < 65536u64)) {
									v209 = v71;
									break 'b33;
								} else {
									v209 = 65536u64;
									break 'b33;
								}
							}
							{ let v: R<4> = splat64(v209 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v188, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v188, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v188, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b30;
						} else {
							break 'b30;
						}
					}
					v199 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = orr_r(v199, splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v182, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v202 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					{ let v: R<4> = v202; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v182, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v182, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v182, 48);
					v205 = orr_r(v133, v182);
					v192 = v205;
					break 'b27;
				} else {
					v192 = v133;
					break 'b27;
				}
			}
			v193 = bic_r(v134, v192);
			v194 = any(&v193);
			if v194 {
				'b38: {
					v213 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v214 = fla((fp as u64).wrapping_add(16384), 4);
					v330 = (fp as u64).wrapping_add(16384);
					v215 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(a2 as u32); i25393e2682c061b1(cx, fp.wrapping_add(19456), v193[0], v193[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v144[0], v144[1], v48[0], v48[1], v213[0], v213[1], v213[2], v213[3], v330) };
					v216 = v65;
					v217 = bic_r(v193, v216);
					{ let v: R<4> = bsl_w(v217, v215, splat64(v71 as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v193, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v193, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v220 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = bsl_r(v217, v220, splat(7u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v193, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v223 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v225 = cne_r(v223, splat(0u32 as u32));
					v226 = and_r(v193, v225);
					v227 = any(&v226);
					if v227 {
						'b39: {
							v230 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v232 = lt64(splat64(65536u64 as u64), v230);
							v233 = and_r(v226, v232);
							v234 = any(&v233);
							if v234 {
								{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v233, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v233, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b39;
							} else {
								break 'b39;
							}
						}
						v243 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = orr_r(v243, splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v226, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b38;
					} else {
						break 'b38;
					}
				}
				'b44: {
					v237 = and_r(v193, v61);
					v238 = any(&v237);
					if v238 {
						v249 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
						v250 = fla((fp as u64).wrapping_add(17152), 4);
						v331 = (fp as u64).wrapping_add(17152);
						v251 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); id8841b4941c8b088(cx, fp.wrapping_add(19456), v237[0], v237[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v51[0], v51[1], v249[0], v249[1], v249[2], v249[3], v331) };
						v253 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), v51));
						v256 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v237, v253), 1);
						v258 = ceq_r(v256, v251);
						v259 = and_r(v237, v258);
						v260 = any(&v259);
						if v260 {
							v276 = add_r(splat(v66 as u32), mul_r(splat(8u32 as u32), v51));
							v279 = ldg_u64_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v259, v276), 1);
							v281 = lt64(v279, splat64(65536u64 as u64));
							v282 = bic_r(v259, v281);
							v284 = bsl_w(v259, bsl_w(v282, splat64(65536u64 as u64), v279), splat64(65536u64 as u64));
							v263 = v284;
							break 'b44;
						} else {
							v263 = splat64(65536u64 as u64);
							break 'b44;
						}
					} else {
						v263 = splat64(65536u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v264 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v265 = ge64(splat64(4294967295u64 as u64), v264);
					v268 = and_r(v265, ge64(splat64(4294967295u64 as u64), v263));
					v269 = and_r(v193, v268);
					v271 = shr64(mul64(v264, v263), (16u64 as u32) % 64);
					v272 = bic_r(v193, v269);
					v273 = any(&v272);
					if v273 {
						v288 = ge64(v264, v263);
						v289 = bic_r(v272, v288);
						v290 = bsl_w(v289, v263, v264);
						v291 = bsl_w(v289, v264, v263);
						v293 = { let c0: R<4> = shr64(v290, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(20992), v272[0], v272[1], c0[0], c0[1], c0[2], c0[3], v291[0], v291[1], v291[2], v291[3]) };
						v294 = bsl_w(v272, v293, v271);
						v297 = v294;
						break 'b47;
					} else {
						v297 = v271;
						break 'b47;
					}
				}
				'b50: {
					{ let v: R<4> = v297; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v193, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v193, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v299 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v301 = cne_r(v299, splat(0u32 as u32));
					v302 = bic_r(v193, v301);
					v303 = any(&v302);
					if v303 {
						v305 = i90a93e801b631938(cx, fp.wrapping_add(19456), v302[0], v302[1], a0, a1, a2, a3[0], a3[1], a3[2], a3[3], v215[0], v215[1], v215[2], v215[3]);
						v306 = bsl_w(v302, v305, splat64(18446744073709551615u64 as u64));
						v309 = v306;
						break 'b50;
					} else {
						v309 = splat64(18446744073709551615u64 as u64);
						break 'b50;
					}
				}
				'b53: {
					v311 = ne64(v309, splat64(18446744073709551615u64 as u64));
					v312 = and_r(v193, v311);
					v313 = any(&v312);
					if v313 {
						{ let v: R<4> = v309; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v312, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v312, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b53;
					} else {
						break 'b53;
					}
				}
				cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v193, 48);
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
}

/// `cache_find`, called.
pub(super) unsafe extern "C" fn i051ff05b060bf234(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v41: u32;
	let mut v29: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v51: u32;
	let mut v56: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: u32;
	let mut v75: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v41 = 4294967295u32;
			break 'b6;
		} else {
			v29 = v25.wrapping_sub(1u32);
			if ((((v25 & v29)) != 0u32)) {
				v41 = 4294967295u32;
				break 'b6;
			} else {
				'b12: {
					v34 = (((v14 as u64)) as *const u64).read_unaligned();
					v36 = ((v34 as u32)).wrapping_add(32u32);
					v37 = i3c841a5c99f964e7(cx, fp.wrapping_add(3072), v1[0], v1[1], a1, a2, a3);
					v38 = (v37 & v29);
					if ((0u32 < v25)) {
						(v43, v44, v45, v46) = (v38, v6, 0u32, v13);
						'l11: loop {
							'b15: {
								v51 = (((a0.wrapping_add(((v36.wrapping_add(4u32.wrapping_mul(v43)) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v51 == 0u32)) {
									v61 = orr_r(v44, v1);
									(v65, v66) = (v61, 4294967295u32);
									break 'b15;
								} else {
									v63 = i795130e9bf784594(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v51, a1, a2, a3);
									if v63 {
										v70 = orr_r(v44, v1);
										(v65, v66) = (v70, v51);
										break 'b15;
									} else {
										(v65, v66) = (v44, v46);
										break 'b15;
									}
								}
							}
							v67 = bic_r(v1, v65);
							v68 = any(&v67);
							if v68 {
								v73 = v45.wrapping_add(1u32);
								v75 = (v43.wrapping_add(1u32) & v29);
								if v68 {
									if ((v73 < v25)) {
										(v43, v44, v45, v46) = (v75, v65, v73, v66);
										continue 'l11;
									} else {
										(v54, v55) = (v65, v66);
										break 'b12;
									}
								} else {
									(v54, v55) = (v65, v66);
									break 'b12;
								}
							} else {
								(v54, v55) = (v65, v66);
								break 'b12;
							}
						}
					} else {
						(v54, v55) = (v6, v13);
						break 'b12;
					}
				}
				v56 = bic_r(v1, v54);
				v57 = if any(&v56) { 4294967295u32 } else { v55 };
				v41 = v57;
				break 'b6;
			}
		}
	}
	return v41;
}

/// `delta_instance`, called.
pub(super) unsafe extern "C" fn i0521637286ba8265(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v56: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32_o(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = ifa213b77fa090d6c(cx, fp.wrapping_add(0), v4[0], v4[1], v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `fx_wants`, called.
pub(super) unsafe extern "C" fn i054c7c4396d495e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				'b10: {
					v22 = (!a2);
					if v22 {
						v28 = v22;
						break 'b10;
					} else {
						v26 = (v14 != 1u32);
						v28 = v26;
						break 'b10;
					}
				}
				if v28 {
					v20 = splat(if v28 { u32::MAX } else { 0 });
					break 'b3;
				} else {
					v31 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
					v20 = v31;
					break 'b3;
				}
			} else {
				'b11: {
					if a2 {
						v33 = (v14 == 2u32);
						v36 = v33;
						break 'b11;
					} else {
						v36 = a2;
						break 'b11;
					}
				}
				if v36 {
					v38 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
					v20 = v38;
					break 'b3;
				} else {
					v20 = splat(if v36 { u32::MAX } else { 0 });
					break 'b3;
				}
			}
		}
	}
	return v20;
}

/// `cand_key`, called.
pub(super) unsafe extern "C" fn i057688f83e0dfd23(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: R<4>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v2 = k;
		v52 = fla((fp as u64).wrapping_add(0), 4);
		v53 = (fp as u64).wrapping_add(0);
		v55 = add64(v52, splat64(a5.wrapping_sub(v53) as u64));
		v10 = 0u32;
		v16 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = ia242a9607cf53ba1(cx, fp.wrapping_add(8192), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = i93fe4c3a998a43b3(cx, fp.wrapping_add(15360), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3, true, v27[0], v27[1], a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = i93fe4c3a998a43b3(cx, fp.wrapping_add(15360), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3, false, v27[0], v27[1], a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `rl_find`, called.
pub(super) unsafe extern "C" fn i05ad92b8f2721b41(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `order_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i05db04cb913ee1cb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v96: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v113: R<2>;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v121: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v150: u32;
	let mut v169: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v163: u32;
	let mut v166: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v45 = 0u32;
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v5, v60);
	v62 = bic_r(v5, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if v63 {
				if ((0u32 < v47)) {
					(v67, v68, v69) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l8: loop {
						'b13: {
							v75 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v81 = v76.wrapping_add((((32u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
							v82 = (((v81 as u64)) as *const u32).read_unaligned();
							v83 = (v82 == 0u32);
							if v83 {
								v96 = splat(if v83 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v107 = splat(if v94 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v103 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v105 = bsl_r(v62, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v107 = v105;
										break 'b18;
									}
								}
								v108 = bsl_r(v62, v107, splat(if v83 { u32::MAX } else { 0 }));
								v96 = v108;
								break 'b13;
							}
						}
						'b19: {
							v97 = v96;
							v98 = and_r(v62, v97);
							v99 = any(&v98);
							if v99 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v98[0], v98[1], v76, 0u32);
								v113 = v98;
								break 'b19;
							} else {
								v113 = v35;
								break 'b19;
							}
						}
						'b24: {
							v114 = bic_r(v62, v113);
							v115 = bic_r(v114, v61);
							v116 = any(&v115);
							if v116 {
								'b25: {
									v121 = a1.wrapping_add((((v67.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
									v124 = a2.wrapping_add(((v67.wrapping_mul(v52) as u64)));
									v125 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v53 as u64) as *const u8, (v125 as u64) as *mut u8, 176);
									v127 = (fp as u64).wrapping_add(32512);
									i48b5b51420496c9e(cx, fp.wrapping_add(37888), v115[0], v115[1], v125, v121, v124);
									v129 = (fp as u64).wrapping_add(52224);
									core::ptr::copy((v129 as u64) as *const u8, (v127 as u64) as *mut u8, 144);
									v132 = (((v127.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
									v134 = (((v127.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
									v135 = bsl_r(v115, splat(v132 as u32), v68);
									v136 = bsl_r(v115, splat(v134 as u32), v69);
									v138 = (((v121.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
									v139 = ifb64803d849ff25c(cx, fp.wrapping_add(37888), v115[0], v115[1], v125, v138);
									v140 = v134;
									v141 = v132;
									v142 = i90ff884150ceea2a(cx, fp.wrapping_add(37888), v115[0], v115[1], v139, v140, v141);
									if v142 {
										v150 = 1u32;
										break 'b25;
									} else {
										v150 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v81 as u64)) as *mut u32).write_unaligned(v150);
									if v142 {
										v156 = v76.wrapping_add((((160u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
										v157 = (((v156 as u64)) as *const u32).read_unaligned();
										(((v156 as u64)) as *mut u32).write_unaligned(v157.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v142 {
										v163 = ib92987887dcbae2e(cx, fp.wrapping_add(20480), v115[0], v115[1], v53, v121, v124, v76, v77);
										v166 = v163;
										break 'b37;
									} else {
										v166 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v115[0], v115[1], v76, v166);
								(v145, v146) = (v135, v136);
								break 'b24;
							} else {
								(v145, v146) = (v68, v69);
								break 'b24;
							}
						}
						if v63 {
							v169 = v67.wrapping_add(1u32);
							if v63 {
								if ((v169 < v47)) {
									(v67, v68, v69) = (v169, v145, v146);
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
		if v63 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v62[0], v62[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `probe_next`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i05f4473db8dbb2a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v21: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v175: bool;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v107: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v208: bool;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v147: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v251: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v162: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v261: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v293: R<2>;
	let mut v264: R<4>;
	let mut v266: R<2>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: R<4>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v262: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v343: R<2>;
	let mut v349: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v379: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v394: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v21 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v21 as u32));
	'l1: loop {
		(v37, v38, v39, v40) = (v33, v4, v34, v35);
		'l2: loop {
			'b7: {
				v41 = any(&v37);
				if v41 {
					v47 = lda_u32(add64(a0, splat64(320u64 as u64)), v37);
					v48 = ceq_r(v47, splat(3u32 as u32));
					v49 = v48;
					v50 = and_r(v37, v49);
					v51 = add64(a0, splat64(328u64 as u64));
					v52 = lda_u32(v51, v50);
					v55 = and_r(v48, cne_r(v52, splat(0u32 as u32)));
					v56 = and_r(v37, v55);
					v57 = any(&v56);
					if v57 {
						'b12: {
							v60 = add64(a0, splat64(332u64 as u64));
							v61 = lda_u32(v60, v56);
							v63 = ceq_r(v61, splat(0u32 as u32));
							v64 = and_r(v56, v63);
							v65 = any(&v64);
							if v65 {
								sta_u32(v51, v64, splat(0u32 as u32));
								v69 = orr_r(v38, v64);
								v72 = v69;
								break 'b12;
							} else {
								v72 = v38;
								break 'b12;
							}
						}
						'b23: {
							v73 = bic_r(v56, v72);
							v74 = bic_r(v73, v39);
							v75 = any(&v74);
							if v75 {
								'b27: {
									v77 = lda_u32(v60, v74);
									sta_u32(v60, v74, sub_r(v77, splat(1u32 as u32)));
									v80 = lda_u32(v51, v74);
									v81 = sub_r(v80, splat(1u32 as u32));
									v82 = add64(a0, splat64(184u64 as u64));
									v84 = lda_u32(add64(v82, splat64(44u64 as u64)), v74);
									v85 = add_r(v84, v81);
									v86 = lda_u64(v82, v74);
									v88 = lda_u64(add64(a0, splat64(352u64 as u64)), v74);
									v94 = lda_u32(add64(v86, add64(v88, mul64(splat64(4u64 as u64), cat_w(v81, R([vdupq_n_u32(0); 2]))))), v74);
									sta_u32(v51, v74, v94);
									v97 = lda_u32(add64(a0, splat64(304u64 as u64)), v74);
									v98 = i714786c97d597209(cx, fp.wrapping_add(1536), v74[0], v74[1], a0[0], a0[1], a0[2], a0[3], v82[0], v82[1], v82[2], v82[3], v85[0], v85[1], v97[0], v97[1]);
									v99 = cne_r(v98, splat((0i64 as i32) as u32));
									v100 = v99;
									v101 = bic_r(v74, v100);
									v102 = any(&v101);
									if v102 {
										v109 = i87a61a28b613ab01(cx, fp.wrapping_add(1536), v101[0], v101[1], a0[0], a0[1], a0[2], a0[3], v82[0], v82[1], v82[2], v82[3], v85[0], v85[1]);
										v110 = bsl_r(v101, v109, v99);
										v113 = v110;
										break 'b27;
									} else {
										v113 = v99;
										break 'b27;
									}
								}
								v114 = v113;
								v115 = and_r(v74, v114);
								v116 = bic_r(v74, v72);
								v117 = bic_r(v116, v115);
								v118 = bic_r(v117, v39);
								v119 = any(&v118);
								if v119 {
									'b45: {
										v122 = lda_u32(add64(a0, splat64(308u64 as u64)), v118);
										v124 = lda_u32(add64(a0, splat64(312u64 as u64)), v118);
										v125 = i0ff2a57e27777a19(cx, fp.wrapping_add(1536), v118[0], v118[1], a0[0], a0[1], a0[2], a0[3], v122[0], v122[1], v124[0], v124[1], v82[0], v82[1], v82[2], v82[3], v85[0], v85[1]);
										v126 = v125;
										v127 = and_r(v118, v126);
										v128 = any(&v127);
										if v128 {
											'b50: {
												v132 = lda_u64(add64(v82, splat64(72u64 as u64)), v127);
												v134 = ne64(v132, splat64(0u64 as u64));
												v135 = and_r(v127, v134);
												v136 = any(&v135);
												if v136 {
													{ let mut b = bits(&v135); if b != 0 { let a = l64(add64(v132, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b50;
												} else {
													break 'b50;
												}
											}
											v150 = bsl_r(v127, v85, v40);
											v151 = orr_r(v39, v127);
											(v139, v140) = (v151, v150);
											break 'b45;
										} else {
											(v139, v140) = (v39, v40);
											break 'b45;
										}
									}
									v141 = bic_r(v118, v72);
									v142 = bic_r(v141, v115);
									v143 = bic_r(v142, v139);
									v144 = any(&v143);
									if v144 {
										v154 = lda_u64(add64(v82, splat64(72u64 as u64)), v143);
										v156 = ne64(v154, splat64(0u64 as u64));
										v157 = and_r(v143, v156);
										v158 = any(&v157);
										if v158 {
											{ let mut b = bits(&v157); if b != 0 { let a = l64(add64(v154, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
											(v105, v106) = (v139, v140);
											break 'b23;
										} else {
											(v105, v106) = (v139, v140);
											break 'b23;
										}
									} else {
										(v105, v106) = (v139, v140);
										break 'b23;
									}
								} else {
									(v105, v106) = (v39, v40);
									break 'b23;
								}
							} else {
								(v105, v106) = (v39, v40);
								break 'b23;
							}
						}
						v107 = bic_r(v73, v105);
						(v37, v38, v39, v40) = (v107, v72, v105, v106);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b14: {
				v43 = bic_r(v33, v39);
				v44 = any(&v43);
				if v44 {
					(v172, v173, v174) = (v43, v39, v40);
					'l13: loop {
						'b26: {
							v175 = any(&v172);
							if v175 {
								v180 = add64(a0, splat64(328u64 as u64));
								v181 = lda_u32(v180, v172);
								v182 = add64(a0, splat64(332u64 as u64));
								v183 = lda_u32(v182, v172);
								v185 = clt_r(v181, v183);
								v186 = and_r(v172, v185);
								v187 = any(&v186);
								if v187 {
									'b34: {
										v190 = add64(a0, splat64(320u64 as u64));
										v191 = lda_u32(v190, v186);
										v193 = ceq_r(v191, splat(1u32 as u32));
										v194 = and_r(v186, v193);
										v195 = bic_r(v186, v193);
										v196 = any(&v194);
										if v196 {
											v200 = lda_u64(add64(a0, splat64(184u64 as u64)), v194);
											v202 = lda_u32(add64(a0, splat64(324u64 as u64)), v194);
											v203 = lda_u32(v180, v194);
											v204 = iaeede52f6f082738(cx, fp.wrapping_add(1536), v194[0], v194[1], v200[0], v200[1], v200[2], v200[3], 0u32, v202[0], v202[1], v203[0], v203[1]);
											v207 = v204;
											break 'b34;
										} else {
											v207 = splat(v21 as u32);
											break 'b34;
										}
									}
									'b48: {
										v208 = any(&v195);
										if v208 {
											'b53: {
												v210 = lda_u32(v190, v195);
												v212 = ceq_r(v210, splat(4u32 as u32));
												v213 = and_r(v195, v212);
												v214 = bic_r(v195, v212);
												v215 = any(&v213);
												if v215 {
													v238 = lda_u32(v180, v213);
													v240 = lda_u64(add64(a0, splat64(184u64 as u64)), v213);
													v242 = lda_u32(add64(a0, splat64(340u64 as u64)), v213);
													v247 = lda_u32(add64(v240, cat_w(add_r(v242, mul_r(splat(4u32 as u32), v238)), R([vdupq_n_u32(0); 2]))), v213);
													v250 = v247;
													break 'b53;
												} else {
													v250 = splat(v21 as u32);
													break 'b53;
												}
											}
											'b67: {
												v251 = any(&v214);
												if v251 {
													'b69: {
														v253 = lda_u32(v190, v214);
														v255 = ceq_r(v253, splat(5u32 as u32));
														v256 = and_r(v214, v255);
														v257 = bic_r(v214, v255);
														v258 = any(&v256);
														if v258 {
															v264 = add64(a0, splat64(184u64 as u64));
															v266 = lda_u32(add64(v264, splat64(44u64 as u64)), v256);
															v268 = lda_u64(add64(v264, splat64(32u64 as u64)), v256);
															v270 = lda_u32(add64(a0, splat64(340u64 as u64)), v256);
															v272 = add64(v268, cat_w(v270, R([vdupq_n_u32(0); 2])));
															v273 = lda_u32(v180, v256);
															v274 = i90fb35fa7aeb0594(cx, fp.wrapping_add(1536), v256[0], v256[1], v272[0], v272[1], v272[2], v272[3], v273[0], v273[1]);
															v276 = add_r(v266, (lo::<2, 4>(v274)));
															v279 = v276;
															break 'b69;
														} else {
															v279 = splat(v21 as u32);
															break 'b69;
														}
													}
													v280 = lda_u32(v180, v257);
													v282 = bsl_r(v214, bsl_r(v257, v280, v279), v250);
													v261 = v282;
													break 'b67;
												} else {
													v261 = v250;
													break 'b67;
												}
											}
											v262 = bsl_r(v195, v261, v207);
											v218 = v262;
											break 'b48;
										} else {
											v218 = v207;
											break 'b48;
										}
									}
									'b64: {
										v219 = lda_u32(v180, v186);
										sta_u32(v180, v186, add_r(v219, splat(1u32 as u32)));
										v222 = add64(a0, splat64(184u64 as u64));
										v224 = lda_u32(add64(v222, splat64(44u64 as u64)), v186);
										v225 = clt_r(v218, v224);
										v226 = v225;
										v227 = bic_r(v186, v226);
										v229 = lda_u32(add64(v222, splat64(48u64 as u64)), v227);
										v232 = orr_r(v225, cge_r(v218, v229));
										v233 = and_r(v186, v232);
										v234 = bic_r(v186, v233);
										v235 = bic_r(v234, v173);
										v236 = any(&v235);
										if v236 {
											'b68: {
												v284 = lda_u32(v190, v235);
												v285 = ceq_r(v284, splat(0u32 as u32));
												v286 = v285;
												v287 = and_r(v235, v286);
												v288 = any(&v287);
												if v288 {
													v296 = lda_u32(add64(a0, splat64(336u64 as u64)), v287);
													v297 = i714786c97d597209(cx, fp.wrapping_add(1536), v287[0], v287[1], a0[0], a0[1], a0[2], a0[3], v222[0], v222[1], v222[2], v222[3], v218[0], v218[1], v296[0], v296[1]);
													v299 = bsl_r(v287, cne_r(v297, splat((0i64 as i32) as u32)), v285);
													v302 = v299;
													break 'b68;
												} else {
													v302 = v285;
													break 'b68;
												}
											}
											'b72: {
												v303 = v302;
												v304 = and_r(v235, v303);
												v305 = any(&v304);
												if v305 {
													v307 = lda_u32(v182, v304);
													sta_u32(v180, v304, v307);
													v309 = orr_r(v233, v304);
													v312 = v309;
													break 'b72;
												} else {
													v312 = v233;
													break 'b72;
												}
											}
											v313 = bic_r(v235, v312);
											v314 = bic_r(v313, v173);
											v315 = any(&v314);
											if v315 {
												'b77: {
													v318 = lda_u32(add64(a0, splat64(304u64 as u64)), v314);
													v319 = i714786c97d597209(cx, fp.wrapping_add(1536), v314[0], v314[1], a0[0], a0[1], a0[2], a0[3], v222[0], v222[1], v222[2], v222[3], v218[0], v218[1], v318[0], v318[1]);
													v320 = cne_r(v319, splat((0i64 as i32) as u32));
													v321 = v320;
													v322 = bic_r(v314, v321);
													v323 = any(&v322);
													if v323 {
														v326 = i87a61a28b613ab01(cx, fp.wrapping_add(1536), v322[0], v322[1], a0[0], a0[1], a0[2], a0[3], v222[0], v222[1], v222[2], v222[3], v218[0], v218[1]);
														v327 = bsl_r(v322, v326, v320);
														v330 = v327;
														break 'b77;
													} else {
														v330 = v320;
														break 'b77;
													}
												}
												'b82: {
													v331 = v330;
													v332 = and_r(v314, v331);
													v333 = any(&v332);
													if v333 {
														'b83: {
															v336 = lda_u64(add64(v222, splat64(72u64 as u64)), v332);
															v338 = ne64(v336, splat64(0u64 as u64));
															v339 = and_r(v332, v338);
															v340 = any(&v339);
															if v340 {
																{ let mut b = bits(&v339); if b != 0 { let a = l64(add64(v336, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																break 'b83;
															} else {
																break 'b83;
															}
														}
														v352 = orr_r(v312, v332);
														v343 = v352;
														break 'b82;
													} else {
														v343 = v312;
														break 'b82;
													}
												}
												v344 = bic_r(v314, v343);
												v345 = bic_r(v344, v173);
												v346 = any(&v345);
												if v346 {
													'b90: {
														v355 = lda_u32(add64(a0, splat64(308u64 as u64)), v345);
														v357 = lda_u32(add64(a0, splat64(312u64 as u64)), v345);
														v358 = i0ff2a57e27777a19(cx, fp.wrapping_add(1536), v345[0], v345[1], a0[0], a0[1], a0[2], a0[3], v355[0], v355[1], v357[0], v357[1], v222[0], v222[1], v222[2], v222[3], v218[0], v218[1]);
														v359 = v358;
														v360 = and_r(v345, v359);
														v361 = any(&v360);
														if v361 {
															'b91: {
																v365 = lda_u64(add64(v222, splat64(72u64 as u64)), v360);
																v367 = ne64(v365, splat64(0u64 as u64));
																v368 = and_r(v360, v367);
																v369 = any(&v368);
																if v369 {
																	{ let mut b = bits(&v368); if b != 0 { let a = l64(add64(v365, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	break 'b91;
																} else {
																	break 'b91;
																}
															}
															v382 = bsl_r(v360, v218, v174);
															v383 = orr_r(v173, v360);
															(v372, v373) = (v383, v382);
															break 'b90;
														} else {
															(v372, v373) = (v173, v174);
															break 'b90;
														}
													}
													v374 = bic_r(v345, v343);
													v375 = bic_r(v374, v372);
													v376 = any(&v375);
													if v376 {
														v386 = lda_u64(add64(v222, splat64(72u64 as u64)), v375);
														v388 = ne64(v386, splat64(0u64 as u64));
														v389 = and_r(v375, v388);
														v390 = any(&v389);
														if v390 {
															{ let mut b = bits(&v389); if b != 0 { let a = l64(add64(v386, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															(v291, v292) = (v372, v373);
															break 'b64;
														} else {
															(v291, v292) = (v372, v373);
															break 'b64;
														}
													} else {
														(v291, v292) = (v372, v373);
														break 'b64;
													}
												} else {
													(v291, v292) = (v173, v174);
													break 'b64;
												}
											} else {
												(v291, v292) = (v173, v174);
												break 'b64;
											}
										} else {
											(v291, v292) = (v173, v174);
											break 'b64;
										}
									}
									v293 = bic_r(v186, v291);
									(v172, v173, v174) = (v293, v291, v292);
									continue 'l13;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v177 = bic_r(v43, v173);
						v178 = any(&v177);
						if v178 {
							v397 = add64(a0, splat64(316u64 as u64));
							v398 = lda_u32(v397, v177);
							v400 = ceq_r(v398, splat(4294967295u32 as u32));
							v401 = and_r(v177, v400);
							v402 = bsl_r(v401, splat(4294967295u32 as u32), v174);
							v403 = orr_r(v173, v401);
							v404 = bic_r(v177, v403);
							v405 = any(&v404);
							if v405 {
								'b49: {
									v408 = add64(a0, splat64(344u64 as u64));
									v409 = lda_u32(v408, v404);
									v411 = ceq_r(v409, splat(0u32 as u32));
									v412 = and_r(v404, v411);
									v413 = any(&v412);
									if v413 {
										sta_u32(v397, v412, splat(4294967295u32 as u32));
										v417 = bsl_r(v412, splat(4294967295u32 as u32), v402);
										v418 = orr_r(v403, v412);
										(v421, v422) = (v418, v417);
										break 'b49;
									} else {
										(v421, v422) = (v403, v402);
										break 'b49;
									}
								}
								v423 = bic_r(v404, v421);
								v424 = any(&v423);
								if v424 {
									v426 = lda_u32(v408, v423);
									sta_u32(v408, v423, sub_r(v426, splat(1u32 as u32)));
									v429 = lda_u32(v397, v423);
									ie0bbf2b639e8089f(cx, fp.wrapping_add(1536), v423[0], v423[1], a0[0], a0[1], a0[2], a0[3], v429[0], v429[1]);
									(v167, v168) = (v421, v422);
									break 'b14;
								} else {
									(v167, v168) = (v421, v422);
									break 'b14;
								}
							} else {
								(v167, v168) = (v403, v402);
								break 'b14;
							}
						} else {
							(v167, v168) = (v173, v174);
							break 'b14;
						}
					}
				} else {
					(v167, v168) = (v39, v40);
					break 'b14;
				}
			}
			v169 = bic_r(v33, v167);
			v170 = any(&v169);
			if v170 {
				(v33, v34, v35) = (v169, v167, v168);
				continue 'l1;
			} else {
				return v168;
			}
		}
	}
}

/// `clif_f16_width`, called.
pub(super) unsafe extern "C" fn i05f56ea94553912a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32_o(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i714a28c407b99ab6(cx, fp.wrapping_add(0), v0[0], v0[1], v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `ch_is_agg`, called.
#[inline]
pub(super) unsafe extern "C" fn i0616efc2d351f857(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v9: R<4>;
	let mut v11: u32;
	v1 = k;
	v8 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v9 = iecd12a3544e560e0(cx, fp.wrapping_add(8192), v1[0], v1[1], a0, v8, a2[0], a2[1], 4u32);
	v11 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
	return eq64(v9, splat64(((v11 as i64)) as u64));
}

