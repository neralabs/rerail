//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_page_remove`, called.
pub(super) unsafe extern "C" fn ia4a034bc49016cbe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<4>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<2, 4>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<2, 4>(v44);
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words2(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `merge_xpasses_more`, called.
pub(super) unsafe extern "C" fn ia4c67f6da15cfce0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: bool;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v60: bool;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v58: bool;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v66: u64;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v90: bool;
	let mut v82: u32;
	let mut v84: u64;
	let mut v85: u32;
	let mut v88: bool;
	'b3: {
		v5 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(60416);
		i0cabbe0a0052c585(cx, fp.wrapping_add(40448), v5[0], v5[1], a0, a1, a2, false, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(40448), v5[0], v5[1], a0, v23);
		v25 = (fp as u64).wrapping_add(21248);
		v26 = (fp as u64).wrapping_add(43520);
		i155a4e818b410361(cx, fp.wrapping_add(40448), v5[0], v5[1], v24, v21, v25.wrapping_sub(v26));
		v30 = (((v25.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v22 as u64)) as *const u32).read_unaligned();
		v32 = ifb64803d849ff25c(cx, fp.wrapping_add(40448), v5[0], v5[1], a0, v31);
		v33 = (fp as u64).wrapping_add(40448);
		core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = v30.wrapping_add(24u64);
				v46 = (((v45 as u64)) as *const u32).read_unaligned();
				if ((v46 >= v44)) {
					v60 = false;
					break 'b6;
				} else {
					v52 = 16u32.wrapping_mul(v46);
					(((v45 as u64)) as *mut u32).write_unaligned(v52);
					v54 = v30.wrapping_add(28u64);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					(((v54 as u64)) as *mut u32).write_unaligned(((v55 ^ 1u32)));
					v58 = (v52 < v44);
					v60 = v58;
					break 'b6;
				}
			}
			'b9: {
				v61 = (fp as u64).wrapping_add(26112);
				v62 = (fp as u64).wrapping_add(56320);
				if940168f123a5736(cx, fp.wrapping_add(40448), v5[0], v5[1], v16, v61.wrapping_sub(v62));
				v65 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = (fp as u64).wrapping_add(33024);
				if940168f123a5736(cx, fp.wrapping_add(40448), v5[0], v5[1], v16, v66.wrapping_sub(v62));
				v70 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v71 = v65.wrapping_add(v70);
				core::ptr::copy((v25 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v73 = (((v33 as u64)) as *const u64).read_unaligned();
				v75 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v76 = v71.wrapping_mul(v75);
				v77 = v30.wrapping_add(32u64);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				if ((v78 >= v76)) {
					v90 = false;
					break 'b9;
				} else {
					v82 = 16u32.wrapping_mul(v78);
					(((v77 as u64)) as *mut u32).write_unaligned(v82);
					v84 = v30.wrapping_add(36u64);
					v85 = (((v84 as u64)) as *const u32).read_unaligned();
					(((v84 as u64)) as *mut u32).write_unaligned(((v85 ^ 1u32)));
					v88 = (v82 < v76);
					v90 = v88;
					break 'b9;
				}
			}
			if v60 {
				v49 = v60;
				break 'b3;
			} else {
				v49 = v90;
				break 'b3;
			}
		}
	}
	return v49;
}

/// `consolidate_place_inner`, called.
pub(super) unsafe extern "C" fn ia4d5acf82017effb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(56832);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(39936), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(39936), v6[0], v6[1], a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(39936), v6[0], v6[1], v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(59904);
			i5eb1e57870d622e9(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v66, v69, true, v122.wrapping_sub(v123));
			v127 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = ifb64803d849ff25c(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v129);
			v131 = (fp as u64).wrapping_add(34816);
			v132 = (fp as u64).wrapping_add(43008);
			i7489e3539928ab5c(cx, fp.wrapping_add(39936), v6[0], v6[1], v130, v127[0], v127[1], v131.wrapping_sub(v132));
			v135 = (((v128 as u64)) as *const u32).read_unaligned();
			v136 = ifb64803d849ff25c(cx, fp.wrapping_add(39936), v6[0], v6[1], v51, v135);
			v137 = fla((fp as u64).wrapping_add(34816), 64);
			{ let c0: R<4> = splat64(v136 as u64); ia63fa2cc26c0b14d(cx, fp.wrapping_add(39936), v6[0], v6[1], v121[0], v121[1], v121[2], v121[3], v137[0], v137[1], v137[2], v137[3], c0[0], c0[1], c0[2], c0[3], v78, a30[0], a30[1], a31, a27) };
			return ;
		}
	}
}

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn ia4dc529cf49d7c37(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = i7f093c5eff2fbced(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i56aa21fd85eda3c0(cx, fp.wrapping_add(9216), v24[0], v24[1], a0, a1, a2[0], a2[1], a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = { let c0: R<2> = splat(0u32 as u32); i543c30cebb7cc633(cx, fp.wrapping_add(9216), v52[0], v52[1], a3, v57[0], v57[1], c0[0], c0[1]) };
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i56aa21fd85eda3c0(cx, fp.wrapping_add(9216), v47[0], v47[1], a0, a1, a2[0], a2[1], v103);
											i66de3f004b0ce84b(cx, fp.wrapping_add(9216), v47[0], v47[1], a6, a7[0], a7[1], v103, v104[0], v104[1], v104[2], v104[3]);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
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
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v109 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v108 as u64)).wrapping_add((a6 as u64))) as *mut u8, v109, 1, v47, splat((-1i64 as i32) as u32));
							i87b854292e080df3(cx, fp.wrapping_add(10752), v47[0], v47[1], a6, a7[0], a7[1], (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `house_header_inner`, called.
pub(super) unsafe extern "C" fn ia4e62c303319d666(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v125: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v130: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u32;
	let mut v144: u64;
	let mut v148: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v36[0], v36[1], v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v36) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v95 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v96 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v36[0], v36[1], a27);
	if ((v96 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v100 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v36[0], v36[1], v96);
			v104 = a1.wrapping_add((((v96.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v107 = a2.wrapping_add(((v96.wrapping_mul(v85) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = a4.wrapping_add(v113);
			v115 = a5.wrapping_add(v113);
			v117 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v118 = (v117 != 0u32);
			if v118 {
				v125 = v118;
				break 'b5;
			} else {
				v122 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v123 = (v122 != 0u32);
				v125 = v123;
				break 'b5;
			}
		}
		if v125 {
			return ;
		} else {
			v130 = add_r(splat(a27.wrapping_sub(v100).wrapping_mul(8u32) as u32), a28);
			v135 = (((v114.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v137 = cge_r(v130, splat(v135 as u32));
			v138 = and_r(v36, v137);
			v139 = bic_r(v36, v138);
			v140 = any(&v139);
			if v140 {
				v143 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v143);
				i4cb43fe64da248f5(cx, fp.wrapping_add(20480), v139[0], v139[1], v144, v107.wrapping_add(16u64), 16u32);
				v148 = (((v107.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v154 = v104.wrapping_add(8u64);
					v155 = (((v154 as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v155);
					(((v156.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v159 = (((v154 as u64)) as *const u32).read_unaligned();
					v160 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v159);
					(((v160.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v163 = (((v154 as u64)) as *const u32).read_unaligned();
					v164 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v163);
					(((v164.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v167 = (((v154 as u64)) as *const u32).read_unaligned();
					v168 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v167);
					(((v168.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v171 = (((v154 as u64)) as *const u32).read_unaligned();
					v172 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v171);
					(((v172.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v154 as u64)) as *const u32).read_unaligned();
					v176 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v175);
					(((v176.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v154 as u64)) as *const u32).read_unaligned();
					v180 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v179);
					(((v180.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v154 as u64)) as *const u32).read_unaligned();
					v184 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v183);
					(((v184.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v154 as u64)) as *const u32).read_unaligned();
					v188 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v187);
					(((v188.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v191 = (((v154 as u64)) as *const u32).read_unaligned();
					v192 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v191);
					(((v192.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v195 = (((v154 as u64)) as *const u32).read_unaligned();
					v196 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v195);
					(((v196.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v154 as u64)) as *const u32).read_unaligned();
					v200 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v199);
					(((v200.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v154 as u64)) as *const u32).read_unaligned();
					v204 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v203);
					(((v204.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v207 = (((v154 as u64)) as *const u32).read_unaligned();
					v208 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v207);
					(((v208.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v211 = (((v154 as u64)) as *const u32).read_unaligned();
					v212 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v211);
					(((v212.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v215 = (((v154 as u64)) as *const u32).read_unaligned();
					v216 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v215);
					(((v216.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v219 = (((v154 as u64)) as *const u32).read_unaligned();
					v220 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v219);
					(((v220.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v154 as u64)) as *const u32).read_unaligned();
					v224 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v223);
					(((v224.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v154 as u64)) as *const u32).read_unaligned();
					v228 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v227);
					(((v228.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v154 as u64)) as *const u32).read_unaligned();
					v232 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v231);
					(((v232.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v154 as u64)) as *const u32).read_unaligned();
					v236 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v235);
					(((v236.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v154 as u64)) as *const u32).read_unaligned();
					v240 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v239);
					(((v240.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v154 as u64)) as *const u32).read_unaligned();
					v244 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v243);
					(((v244.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v154 as u64)) as *const u32).read_unaligned();
					v248 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v247);
					(((v248.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v154 as u64)) as *const u32).read_unaligned();
					v252 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v251);
					(((v252.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v154 as u64)) as *const u32).read_unaligned();
					v256 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v255);
					(((v256.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v154 as u64)) as *const u32).read_unaligned();
					v260 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v259);
					(((v260.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v154 as u64)) as *const u32).read_unaligned();
					v264 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v263);
					(((v264.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v154 as u64)) as *const u32).read_unaligned();
					v268 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v267);
					(((v268.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v154 as u64)) as *const u32).read_unaligned();
					v272 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v271);
					(((v272.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v154 as u64)) as *const u32).read_unaligned();
					v276 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v275);
					(((v276.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v154 as u64)) as *const u32).read_unaligned();
					v280 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v279);
					(((v280.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v154 as u64)) as *const u32).read_unaligned();
					v284 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v283);
					v285 = (((v154 as u64)) as *const u32).read_unaligned();
					v286 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v139[0], v139[1], v95, v285);
					v288 = (((v286.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v139[0], v139[1], v284, v288);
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

/// `wave_head_write_inner`, called.
pub(super) unsafe extern "C" fn ia54fa0f126c229c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v14: R<2>;
	let mut v57: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: u32;
	let mut v89: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: u32;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v218: u32;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v300: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v313: R<4>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v363: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v319: u32;
	let mut v322: R<4>;
	let mut v371: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v474: u32;
	let mut v475: u64;
	let mut v476: u64;
	let mut v478: R<2>;
	let mut v481: R<2>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v513: R<2>;
	let mut v515: R<4>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v531: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v393: R<4>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v373: R<2>;
	let mut v376: R<4>;
	let mut v385: R<2>;
	let mut v408: bool;
	let mut v404: R<2>;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v549: R<2>;
	let mut v555: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v577: R<4>;
	let mut v580: R<2>;
	let mut v581: u32;
	let mut v399: u32;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v560: u32;
	let mut v561: u64;
	let mut v562: R<4>;
	let mut v564: R<2>;
	let mut v582: bool;
	let mut v428: R<4>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v410: R<2>;
	let mut v413: R<4>;
	let mut v570: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v434: u32;
	let mut v594: R<4>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v600: u32;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v616: R<4>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v627: u32;
	let mut v628: u64;
	let mut v629: R<4>;
	let mut v630: u64;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v658: u32;
	v14 = k;
	v57 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(50176);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(33280), v14[0], v14[1], v78.wrapping_sub(v79));
	v82 = fla((fp as u64).wrapping_add(7936), 176);
	v83 = (l64(v82)[first(&v14) & 7] as u64);
	core::ptr::copy((v83 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v85 = i21caf6f2fed31640(cx, fp.wrapping_add(33280), v14[0], v14[1], a27);
	if ((v85 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v89 = i7ae4700ab417ae6a(cx, fp.wrapping_add(33280), v14[0], v14[1], v85);
			v93 = a1.wrapping_add((((v85.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v96 = a2.wrapping_add(((v85.wrapping_mul(v76) as u64)));
			v102 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v103 = a4.wrapping_add(v102);
			v104 = a5.wrapping_add(v102);
			v106 = (((v104.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v107 = (v106 != 0u32);
			if v107 {
				v114 = v107;
				break 'b5;
			} else {
				v111 = (((v104.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v112 = (v111 != 0u32);
				v114 = v112;
				break 'b5;
			}
		}
		if v114 {
			return ;
		} else {
			v119 = add_r(splat(a27.wrapping_sub(v89).wrapping_mul(8u32) as u32), a28);
			v124 = (((v103.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v14, v126);
			v128 = bic_r(v14, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v93.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v128[0], v128[1], v78, v132);
				v135 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v128[0], v128[1], v78, v135);
				v138 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v128[0], v128[1], v78, v138);
				v141 = (((v93.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v128[0], v128[1], v78, v141);
				v144 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v128[0], v128[1], v78, v144);
				v147 = (((v93.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v148 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v128[0], v128[1], v78, v147);
				v149 = v145.wrapping_add(324u64);
				v150 = (((v149 as u64)) as *const u32).read_unaligned();
				v154 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v150 as u32), v119), splat(3u32 as u32))));
				v157 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v128, v154), 1);
				v160 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v161 = and_r(v128, v160);
				v162 = orr_r(v127, v161);
				v163 = bic_r(v128, v162);
				v164 = any(&v163);
				if v164 {
					v167 = (((v96 as u64)) as *const u32).read_unaligned();
					v169 = (((v96.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v170 = i366067f2b175f516(cx, fp.wrapping_add(33280), v163[0], v163[1], v133, v142, v145, v119[0], v119[1], v167);
					v171 = i800abc9b0fc0e96f(cx, fp.wrapping_add(33280), v163[0], v163[1], v133, v142, v145, v119[0], v119[1], v167, v169);
					v172 = cne_r(v171, splat(4294967295u32 as u32));
					v174 = and_r(v172, cne_r(v171, splat(4294967294u32 as u32)));
					v176 = and_r(v174, cne_r(v171, splat(4294967293u32 as u32)));
					v180 = ceq_r(and_r(v176, cne_r(v171, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v181 = and_r(v163, v180);
					v182 = orr_r(v162, v181);
					v183 = bic_r(v163, v182);
					v184 = any(&v183);
					if v184 {
						'b18: {
							v187 = (((v149 as u64)) as *const u32).read_unaligned();
							v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v187 as u32), v119), splat(0u32 as u32))));
							v194 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v183, v191), 1);
							v195 = ibabb753c96cf243a(cx, fp.wrapping_add(33280), v183[0], v183[1], v133, v194[0], v194[1], v167);
							v196 = and_r(v157, splat(268435455u32 as u32));
							v197 = add_r(v195, splat(8u32 as u32));
							v200 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v183, v197), 1);
							v201 = v93.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v183[0], v183[1], v78, v202);
							v204 = v93.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v183[0], v183[1], v78, v205);
							v208 = (((v93.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v209 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v183[0], v183[1], v78, v208);
							v210 = (fp as u64).wrapping_add(23552);
							v211 = (fp as u64).wrapping_add(36864);
							i03e130c56ffe4eeb(cx, fp.wrapping_add(33280), v183[0], v183[1], v93, v203, v206, 5u32, v169, 2u32, v209, v210.wrapping_sub(v211));
							v214 = fla((fp as u64).wrapping_add(23552), 56);
							v215 = (l64(v214)[first(&v183) & 7] as u64);
							core::ptr::copy((v215 as u64) as *const u8, (v210 as u64) as *mut u8, 56);
							v218 = (((v210.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v220 = add_r(splat(v169.wrapping_mul(8u32) as u32), v171);
							v222 = (((v142.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v225 = add_r(add_r(splat(v222 as u32), mul_r(splat(128u32 as u32), v220)), splat(8u32 as u32));
							v228 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v183, v225), 1);
							v229 = cne_r(v228, splat(0u32 as u32));
							v230 = { let c0: R<4> = splat64(v133 as u64); i7eb7e211d8525423(cx, fp.wrapping_add(33280), v183[0], v183[1], c0[0], c0[1], c0[2], c0[3], v142, v145, v119[0], v119[1], v167) };
							v232 = cne_r(v230, splat(4294967295u32 as u32));
							v233 = and_r(v183, v232);
							v234 = any(&v233);
							if v234 {
								v237 = i483ee57adf5a110b(cx, fp.wrapping_add(33280), v233[0], v233[1], v78, v133, v136, v139, v142, v210, v145, v148, v119[0], v119[1], v167, v169);
								v239 = ceq_r(v237, splat(4294967295u32 as u32));
								v240 = and_r(v233, v239);
								v241 = orr_r(v182, v240);
								v242 = bic_r(v233, v241);
								v243 = any(&v242);
								if v243 {
									'b24: {
										v250 = mul_r(splat(4u32 as u32), v237);
										v253 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v250, splat(2u32 as u32))));
										v256 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v242, v253), 1);
										v257 = cat_w(v256, R([vdupq_n_u32(0); 2]));
										v260 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v250, splat(1u32 as u32))));
										v263 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v242, v260), 1);
										v266 = add64(v257, sx64(v263));
										v267 = cne_r(v196, splat(268435455u32 as u32));
										v270 = and_r(v267, cne_r(v196, splat(268435454u32 as u32)));
										v271 = and_r(v242, v270);
										v272 = any(&v271);
										if v272 {
											v275 = add_r(splat(5u32 as u32), v171);
											v279 = ldg_u32_o((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v271, v275), 4);
											v280 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v271[0], v271[1], v78, v279[0], v279[1]);
											(v298, v299) = (v271, 0u32);
											'l23: loop {
												'b35: {
													v300 = any(&v298);
													if v300 {
														v308 = clt_r(splat(v299 as u32), v200);
														v309 = and_r(v298, v308);
														v310 = any(&v309);
														if v310 {
															v313 = icf226cc2f9e183eb(cx, fp.wrapping_add(33280), v309[0], v309[1], v78, v133, v136, v139, v142, v210, v145, v119[0], v119[1], v195[0], v195[1], v299);
															{ let c0: R<2> = splat(v299 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v309[0], v309[1], v280[0], v280[1], v280[2], v280[3], v196[0], v196[1], c0[0], c0[1], v313[0], v313[1], v313[2], v313[3]) };
															v315 = bic_r(v309, v241);
															v316 = any(&v315);
															if v316 {
																v319 = v299.wrapping_add(1u32);
																(v298, v299) = (v315, v319);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v302 = bic_r(v271, v241);
													v303 = v229;
													v304 = and_r(v302, v303);
													v305 = any(&v304);
													if v305 {
														v322 = ia79a745070fe9ee9(cx, fp.wrapping_add(33280), v304[0], v304[1], v78, v133, v142, v210, v145, v119[0], v119[1]);
														i728e0eb191f338b1(cx, fp.wrapping_add(33280), v304[0], v304[1], v280[0], v280[1], v280[2], v280[3], v196[0], v196[1], v200[0], v200[1], v322[0], v322[1], v322[2], v322[3]);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v327 = eq64(v257, splat64((0i64 as i64) as u64));
												v328 = bic_r(v302, v327);
												v329 = bsl_r(v328, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v331 = lda_u64_o(add64(v280, splat64(600u64 as u64)), v302);
												sta_u32_o(add64(v280, add64(v331, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 2])))), v302, v329);
												i547a68874960ae16(cx, fp.wrapping_add(34816), v302[0], v302[1], v280[0], v280[1], v280[2], v280[3], v196[0], v196[1], v329[0], v329[1]);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v285 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v250, splat(3u32 as u32))));
									v288 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v242, v285), 1);
									v289 = eq64(v257, v266);
									v292 = orr_r(v289, ceq_r(v288, splat(268435455u32 as u32)));
									v293 = and_r(v242, v292);
									v294 = orr_r(v241, v293);
									v295 = bic_r(v242, v294);
									v296 = any(&v295);
									if v296 {
										'b44: {
											v340 = { let c0: R<4> = splat64(v133 as u64); i7eb7e211d8525423(cx, fp.wrapping_add(35328), v295[0], v295[1], c0[0], c0[1], c0[2], c0[3], v142, v145, v119[0], v119[1], v167) };
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v340), splat(4u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v295, v344), 1);
											v349 = add_r(splat(5u32 as u32), and_r(v347, splat(7)));
											v353 = ldg_u32_o((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v295, v349), 4);
											v354 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v295[0], v295[1], v78, v353[0], v353[1]);
											v356 = lt64s(splat64((0i64 as i64) as u64), v257);
											v357 = and_r(v295, v356);
											v358 = any(&v357);
											if v358 {
												(v369, v370) = (v357, 0u32);
												'l43: loop {
													'b57: {
														v371 = any(&v369);
														if v371 {
															v388 = clt_r(splat(v370 as u32), v200);
															v389 = and_r(v369, v388);
															v390 = any(&v389);
															if v390 {
																v393 = icf226cc2f9e183eb(cx, fp.wrapping_add(33280), v389[0], v389[1], v78, v133, v136, v139, v142, v210, v145, v119[0], v119[1], v195[0], v195[1], v370);
																{ let c0: R<2> = splat(v370 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v389[0], v389[1], v354[0], v354[1], v354[2], v354[3], v288[0], v288[1], c0[0], c0[1], v393[0], v393[1], v393[2], v393[3]) };
																v395 = bic_r(v389, v294);
																v396 = any(&v395);
																if v396 {
																	v399 = v370.wrapping_add(1u32);
																	(v369, v370) = (v395, v399);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v373 = bic_r(v357, v294);
													i728e0eb191f338b1(cx, fp.wrapping_add(33280), v373[0], v373[1], v354[0], v354[1], v354[2], v354[3], v288[0], v288[1], v200[0], v200[1], v257[0], v257[1], v257[2], v257[3]);
													v376 = lda_u64(add64(v354, splat64(600u64 as u64)), v373);
													sta_u32_o(add64(v354, add64(v376, cat_w(mul_r(splat(4u32 as u32), v288), R([vdupq_n_u32(0); 2])))), v373, splat((-1i64 as i32) as u32));
													{ let c0: R<2> = splat((-1i64 as i32) as u32); i547a68874960ae16(cx, fp.wrapping_add(34816), v373[0], v373[1], v354[0], v354[1], v354[2], v354[3], v288[0], v288[1], c0[0], c0[1]) };
													v385 = bsl_r(v373, add_r(v288, splat(1u32 as u32)), v288);
													v363 = v385;
													break 'b44;
												}
											} else {
												v363 = v288;
												break 'b44;
											}
										}
										'b59: {
											v365 = lt64s(splat64((0i64 as i64) as u64), v266);
											v366 = and_r(v295, v365);
											v367 = any(&v366);
											if v367 {
												(v406, v407) = (v366, 0u32);
												'l58: loop {
													'b72: {
														v408 = any(&v406);
														if v408 {
															v423 = clt_r(splat(v407 as u32), v200);
															v424 = and_r(v406, v423);
															v425 = any(&v424);
															if v425 {
																v428 = icf226cc2f9e183eb(cx, fp.wrapping_add(33280), v424[0], v424[1], v78, v133, v136, v139, v142, v210, v145, v119[0], v119[1], v195[0], v195[1], v407);
																{ let c0: R<2> = splat(v407 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v424[0], v424[1], v354[0], v354[1], v354[2], v354[3], v363[0], v363[1], c0[0], c0[1], v428[0], v428[1], v428[2], v428[3]) };
																v430 = bic_r(v424, v294);
																v431 = any(&v430);
																if v431 {
																	v434 = v407.wrapping_add(1u32);
																	(v406, v407) = (v430, v434);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v410 = bic_r(v366, v294);
													i728e0eb191f338b1(cx, fp.wrapping_add(33280), v410[0], v410[1], v354[0], v354[1], v354[2], v354[3], v363[0], v363[1], v200[0], v200[1], v266[0], v266[1], v266[2], v266[3]);
													v413 = lda_u64(add64(v354, splat64(600u64 as u64)), v410);
													sta_u32_o(add64(v354, add64(v413, cat_w(mul_r(splat(4u32 as u32), v363), R([vdupq_n_u32(0); 2])))), v410, splat((1i64 as i32) as u32));
													{ let c0: R<2> = splat((1i64 as i32) as u32); i547a68874960ae16(cx, fp.wrapping_add(34816), v410[0], v410[1], v354[0], v354[1], v354[2], v354[3], v363[0], v363[1], c0[0], c0[1]) };
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v404 = orr_r(v294, v295);
										v246 = v404;
										break 'b18;
									} else {
										v246 = v294;
										break 'b18;
									}
								} else {
									v246 = v241;
									break 'b18;
								}
							} else {
								v246 = v182;
								break 'b18;
							}
						}
						v247 = bic_r(v183, v246);
						v248 = any(&v247);
						if v248 {
							v438 = ceq_r(v196, splat(268435455u32 as u32));
							v439 = and_r(v247, v438);
							v440 = orr_r(v246, v439);
							v441 = bic_r(v247, v440);
							v442 = any(&v441);
							if v442 {
								'b38: {
									v445 = (((v149 as u64)) as *const u32).read_unaligned();
									v449 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v445 as u32), v119), splat(2u32 as u32))));
									v452 = ldg_u32_o((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v441, v449), 1);
									v454 = v452;
									v455 = id9820ac68ecd37ce(cx, fp.wrapping_add(33280), v441[0], v441[1], v133, v142, v145, v119[0], v119[1], v167, v169);
									v456 = i798ba1e026f4447c(cx, fp.wrapping_add(33280), v441[0], v441[1], v78, v133, v136, v139, v142, v210, v145, v148, v119[0], v119[1], v195[0], v195[1], v455[0], v455[1], v167, v169);
									v458 = and_r(v229, splat(if ((v218 != 0u32)) { u32::MAX } else { 0 }));
									v459 = v458;
									v460 = and_r(v441, v459);
									v461 = any(&v460);
									if v461 {
										v464 = fla((fp as u64).wrapping_add(28160), 128);
										v465 = { let c0: R<4> = splat64(v78 as u64); let c1: R<4> = splat64(v133 as u64); let c2: R<4> = splat64(v136 as u64); let c3: R<4> = splat64(v139 as u64); let c4: R<4> = splat64(v142 as u64); let c5: R<4> = splat64(v210 as u64); let c6: R<4> = splat64(v145 as u64); i24db6bc6e87e7b8a(cx, fp.wrapping_add(33280), v460[0], v460[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], v119[0], v119[1], v195[0], v195[1], v464[0], v464[1], v464[2], v464[3]) };
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v468 = v454;
									v470 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v468.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v471 = and_r(v441, v470);
									v472 = any(&v471);
									if v472 {
										'b60: {
											v474 = (((v201 as u64)) as *const u32).read_unaligned();
											v475 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v471[0], v471[1], v78, v474);
											v476 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v78 as u64) as *const u8, (v476 as u64) as *mut u8, 176);
											v478 = mul_r(splat(8u32 as u32), v170);
											v481 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v478, splat(2u32 as u32))));
											v483 = add64(splat64(v142 as u64), cat_w(v481, R([vdupq_n_u32(0); 2])));
											v484 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v471, v481), 1);
											v485 = idf6c1b76d277655e(cx, fp.wrapping_add(40960), v471[0], v471[1], v476, v148, v456[0], v456[1], v200[0], v200[1], v484[0], v484[1]);
											v486 = mul_r(splat(8u32 as u32), v196);
											v489 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v489, 1, v471, v170);
											v495 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v495, 1, v471, v485);
											v501 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v501, 1, v471, splat(0u32 as u32));
											v507 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v507, 1, v471, splat(268435455u32 as u32));
											v513 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(4u32 as u32))));
											v515 = add64(splat64(v475 as u64), cat_w(v513, R([vdupq_n_u32(0); 2])));
											v516 = and_r(v471, v459);
											v517 = bic_r(v471, v459);
											v518 = any(&v516);
											if v518 {
												v525 = ld_u32((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v516, v481), 1);
												v528 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v478, splat(1u32 as u32))));
												v531 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v516, v528), 1);
												v533 = { let c0: R<2> = sub_r(v531, splat(1u32 as u32)); if2696be006aa24a7(cx, fp.wrapping_add(33280), v516[0], v516[1], v78, v525[0], v525[1], v485[0], v485[1], c0[0], c0[1]) };
												v534 = lo::<2, 4>(v533);
												v537 = v534;
												break 'b60;
											} else {
												v537 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v513, 1, v471, bsl_r(v517, splat(0u32 as u32), v537));
											v542 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(5u32 as u32))));
											v544 = add64(splat64(v475 as u64), cat_w(v542, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v542, 1, v471, bsl_r(v517, splat(0u32 as u32), splat(1u32 as u32)));
											v549 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v549, 1, v471, splat(0u32 as u32));
											v555 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v486, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v475 as u64))) as *mut u8, v555, 1, v471, splat(0u32 as u32));
											if v518 {
												v560 = (((v204 as u64)) as *const u32).read_unaligned();
												v561 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v516[0], v516[1], v78, v560);
												v562 = fla((fp as u64).wrapping_add(28160), 128);
												v564 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												{ let c0: R<4> = splat64(v78 as u64); let c1: R<4> = splat64(v142 as u64); let c2: R<4> = splat64(v210 as u64); let c3: R<4> = splat64(v561 as u64); let c4: R<2> = splat(if false { u32::MAX } else { 0 }); let c5: R<2> = orr_r(v564, add_r(v196, splat(1u32 as u32))); i5010428c92653563(cx, fp.wrapping_add(33280), v516[0], v516[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v171[0], v171[1], v562[0], v562[1], v562[2], v562[3], v200[0], v200[1], c4[0], c4[1], c5[0], c5[1]) };
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v570 = orr_r(v440, v471);
										v521 = v570;
										break 'b54;
									} else {
										v521 = v440;
										break 'b54;
									}
								}
								v522 = bic_r(v441, v521);
								v523 = any(&v522);
								if v523 {
									v572 = add_r(splat(5u32 as u32), v171);
									v576 = ldg_u32_o((0u64.wrapping_add((v93 as u64))) as *const u8, ix_on(v522, v572), 4);
									v577 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v522[0], v522[1], v78, v576[0], v576[1]);
									(v580, v581) = (v522, 0u32);
									'l69: loop {
										'b80: {
											v582 = any(&v580);
											if v582 {
												v589 = clt_r(splat(v581 as u32), v200);
												v590 = and_r(v580, v589);
												v591 = any(&v590);
												if v591 {
													v594 = icf226cc2f9e183eb(cx, fp.wrapping_add(33280), v590[0], v590[1], v78, v133, v136, v139, v142, v210, v145, v119[0], v119[1], v195[0], v195[1], v581);
													{ let c0: R<2> = splat(v581 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v590[0], v590[1], v577[0], v577[1], v577[2], v577[3], v196[0], v196[1], c0[0], c0[1], v594[0], v594[1], v594[2], v594[3]) };
													v596 = bic_r(v590, v521);
													v597 = any(&v596);
													if v597 {
														v600 = v581.wrapping_add(1u32);
														(v580, v581) = (v596, v600);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v584 = v229;
											v585 = and_r(v522, v584);
											v586 = any(&v585);
											if v586 {
												v606 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v456), splat(2u32 as u32))));
												v609 = ldg_u32_o((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v585, v606), 1);
												{ let c0: R<4> = cat_w(sub_r(splat(4294967295u32 as u32), v609), R([vdupq_n_u32(0); 2])); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v585[0], v585[1], v577[0], v577[1], v577[2], v577[3], v196[0], v196[1], v200[0], v200[1], c0[0], c0[1], c0[2], c0[3]) };
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v616 = lda_u64_o(add64(v577, splat64(600u64 as u64)), v522);
											sta_u32_o(add64(v577, add64(v616, cat_w(mul_r(splat(4u32 as u32), v196), R([vdupq_n_u32(0); 2])))), v522, v468);
											i547a68874960ae16(cx, fp.wrapping_add(34816), v522[0], v522[1], v577[0], v577[1], v577[2], v577[3], v196[0], v196[1], v468[0], v468[1]);
											v624 = and_r(v522, v459);
											v625 = any(&v624);
											if v625 {
												v627 = (((v204 as u64)) as *const u32).read_unaligned();
												v628 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v624[0], v624[1], v78, v627);
												v629 = fla((fp as u64).wrapping_add(28160), 128);
												v630 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v78 as u64) as *const u8, (v630 as u64) as *mut u8, 176);
												v635 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v170), splat(2u32 as u32))));
												v638 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v624, v635), 1);
												v639 = idf6c1b76d277655e(cx, fp.wrapping_add(40960), v624[0], v624[1], v630, v148, v456[0], v456[1], v200[0], v200[1], v638[0], v638[1]);
												v640 = cne_r(v639, splat(4294967295u32 as u32));
												v641 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												{ let c0: R<4> = splat64(v78 as u64); let c1: R<4> = splat64(v142 as u64); let c2: R<4> = splat64(v210 as u64); let c3: R<4> = splat64(v628 as u64); let c4: R<2> = orr_r(v641, add_r(v196, splat(1u32 as u32))); i5010428c92653563(cx, fp.wrapping_add(33280), v624[0], v624[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v171[0], v171[1], v629[0], v629[1], v629[2], v629[3], v200[0], v200[1], v640[0], v640[1], c4[0], c4[1]) };
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v649 = and_r(v458, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v468.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
										v650 = and_r(v522, v649);
										v651 = any(&v650);
										if v651 {
											v653 = (((v204 as u64)) as *const u32).read_unaligned();
											v654 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v650[0], v650[1], v78, v653);
											v655 = (((v201 as u64)) as *const u32).read_unaligned();
											v656 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v650[0], v650[1], v78, v655);
											v658 = (((v656.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											{ let c0: R<4> = splat64(v654 as u64); let c1: R<2> = splat(v658 as u32); i7d94e14a43a7d4a2(cx, fp.wrapping_add(33280), v650[0], v650[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v171[0], v171[1], v577[0], v577[1], v577[2], v577[3], v196[0], v196[1]) };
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
}

/// `chains_count`'s chunk of every lane.
pub(super) unsafe fn ia56ce71273ddd2ba(cx: Cx) {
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
	i490920f08c573114(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `replace_group`, called.
pub(super) unsafe extern "C" fn ia59ba90913742cb2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v40: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v41: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v68: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v86: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v100: R<2>;
	let mut v90: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v92: R<2>;
	let mut v118: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v140: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v147: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v181: u32;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: u32;
	'b3: {
		v3 = k;
		v19 = 0u32;
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v30 = (v21 as u32);
		v31 = (v23 != 0u32);
		if v31 {
			v40 = 0u32;
			break 'b3;
		} else {
			v35 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v37 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v35 < v37)) {
				v40 = v35;
				break 'b3;
			} else {
				v40 = v37;
				break 'b3;
			}
		}
	}
	'b8: {
		v41 = (v25 != 0u32);
		if v41 {
			v47 = v41;
			break 'b8;
		} else {
			v47 = v31;
			break 'b8;
		}
	}
	'b11: {
		if v47 {
			v49 = (v30 != 4294967295u32);
			v52 = v49;
			break 'b11;
		} else {
			v52 = v47;
			break 'b11;
		}
	}
	'b16: {
		if v52 {
			if ((v30 == 4294967295u32)) {
				v57 = 0u32;
				break 'b16;
			} else {
				v60 = (fp as u64).wrapping_add(17664);
				v61 = (fp as u64).wrapping_add(29696);
				i494f3c76fea64db8(cx, fp.wrapping_add(20992), v3[0], v3[1], a0, v30, v60.wrapping_sub(v61));
				v64 = fla((fp as u64).wrapping_add(17664), 80);
				v65 = (l64(v64)[first(&v3) & 7] as u64);
				core::ptr::copy((v65 as u64) as *const u8, (v60 as u64) as *mut u8, 80);
				v68 = (((v60.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v57 = v68;
				break 'b16;
			}
		} else {
			v57 = 0u32;
			break 'b16;
		}
	}
	(v70, v71, v72) = (v3, a4, splat(0u32 as u32));
	'l17: loop {
		'b22: {
			v73 = any(&v70);
			if v73 {
				v76 = clt_r(v71, splat(v57 as u32));
				v77 = and_r(v70, v76);
				v78 = any(&v77);
				if v78 {
					'b27: {
						if v31 {
							v84 = { let c0: R<2> = splat(0u32 as u32); ia4dc529cf49d7c37(cx, fp.wrapping_add(19968), v77[0], v77[1], a0, v30, v71[0], v71[1], a2, v27, v23.wrapping_sub(1u32), 0u64, c0[0], c0[1]) };
							v88 = v84;
							break 'b27;
						} else {
							v86 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(0u32 as u32); i3e92d3154706cd36(cx, fp.wrapping_add(19968), v77[0], v77[1], c0[0], c0[1], c0[2], c0[3], v30, v71[0], v71[1], a2, v27, 0u64, c1[0], c1[1]) };
							v88 = v86;
							break 'b27;
						}
					}
					v90 = bsl_r(v77, add_r(v72, v88), v72);
					if v78 {
						v92 = add_r(v71, splat(a5 as u32));
						(v70, v71, v72) = (v77, v92, v90);
						continue 'l17;
					} else {
						(v95, v96, v97) = (v3, a4, v90);
						break 'b22;
					}
				} else {
					(v95, v96, v97) = (v3, a4, v72);
					break 'b22;
				}
			} else {
				(v95, v96, v97) = (v3, a4, v72);
				break 'b22;
			}
		}
		'l22: loop {
			'b30: {
				v98 = any(&v95);
				if v98 {
					v108 = clt_r(v96, splat(v40 as u32));
					v109 = and_r(v95, v108);
					v110 = any(&v109);
					if v110 {
						v113 = { let c0: R<2> = splat(0u32 as u32); ib5be85581859deff(cx, fp.wrapping_add(11776), v109[0], v109[1], a0, v30, a2, v96[0], v96[1], v27, v29, 0u64, c0[0], c0[1]) };
						v115 = bsl_r(v109, add_r(v97, v113), v97);
						if v110 {
							v118 = add_r(v96, splat(a5 as u32));
							(v95, v96, v97) = (v109, v118, v115);
							continue 'l22;
						} else {
							v100 = v115;
							break 'b30;
						}
					} else {
						v100 = v97;
						break 'b30;
					}
				} else {
					v100 = v97;
					break 'b30;
				}
			}
			'b37: {
				v101 = ie37235c5b47f07a6(cx, fp.wrapping_add(11776), v3[0], v3[1], v100[0], v100[1], a4[0], a4[1], a5, a6);
				v103 = ceq_r(a4, splat(0u32 as u32));
				v104 = and_r(v3, v103);
				v105 = any(&v104);
				if v105 {
					v121 = a7.wrapping_add(0u64);
					v122 = i76ea9d4889931dc6(cx, fp.wrapping_add(11776), v104[0], v104[1], a3, v101);
					(((v121 as u64)) as *mut u32).write_unaligned(v122);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b41: {
				v128 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v57)) {
					(v131, v132) = (0u32, splat(0u32 as u32));
					'l40: loop {
						'b48: {
							v133 = add_r(splat(v131 as u32), a4);
							v135 = clt_r(v133, splat(v57 as u32));
							v136 = and_r(v3, v135);
							v137 = bic_r(v3, v135);
							v138 = any(&v136);
							if v138 {
								if v31 {
									v161 = i7012da29aa050850(cx, fp.wrapping_add(19968), v136[0], v136[1], a0, v30, v133[0], v133[1], a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
									v147 = v161;
									break 'b48;
								} else {
									v163 = ib5f0770635c56548(cx, fp.wrapping_add(19968), v136[0], v136[1], a0, v30, v133[0], v133[1], a2, v27, 0u64, 0u32);
									v147 = v163;
									break 'b48;
								}
							} else {
								v147 = splat(v19 as u32);
								break 'b48;
							}
						}
						'b56: {
							v148 = bsl_r(v137, splat(0u32 as u32), v147);
							v149 = (fp as u64).wrapping_add(10496);
							v150 = (fp as u64).wrapping_add(14848);
							i7f14204c8602f79f(cx, fp.wrapping_add(11776), v3[0], v3[1], v148[0], v148[1], a4[0], a4[1], a5, a6, v149.wrapping_sub(v150));
							v153 = cne_r(v148, splat(0u32 as u32));
							v156 = and_r(v153, splat(if ((v128 != 4294967295u32)) { u32::MAX } else { 0 }));
							v157 = and_r(v3, v156);
							v158 = any(&v157);
							if v158 {
								v165 = add_r(splat(v128 as u32), v132);
								v166 = fla((fp as u64).wrapping_add(10496), 8);
								v167 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v168 = add_r(v165, v167);
								if v31 {
									v177 = ia4dc529cf49d7c37(cx, fp.wrapping_add(19968), v157[0], v157[1], a0, v30, v133[0], v133[1], a2, v27, v23.wrapping_sub(1u32), a3, v168[0], v168[1]);
									break 'b56;
								} else {
									v179 = { let c0: R<4> = splat64(a0 as u64); i3e92d3154706cd36(cx, fp.wrapping_add(19968), v157[0], v157[1], c0[0], c0[1], c0[2], c0[3], v30, v133[0], v133[1], a2, v27, a3, v168[0], v168[1]) };
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						v171 = fla((fp as u64).wrapping_add(10500), 8);
						v172 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v173 = add_r(v132, v172);
						v174 = any(&v3);
						if v174 {
							v181 = v131.wrapping_add(a5);
							if v174 {
								if ((v181 < v57)) {
									(v131, v132) = (v181, v173);
									continue 'l40;
								} else {
									v140 = v173;
									break 'b41;
								}
							} else {
								v140 = v173;
								break 'b41;
							}
						} else {
							v140 = v173;
							break 'b41;
						}
					}
				} else {
					v140 = splat(0u32 as u32);
					break 'b41;
				}
			}
			if ((0u32 < v40)) {
				(v189, v190) = (0u32, v140);
				'l49: loop {
					'b57: {
						v191 = add_r(splat(v189 as u32), a4);
						v193 = clt_r(v191, splat(v40 as u32));
						v194 = and_r(v3, v193);
						v195 = bic_r(v3, v193);
						v196 = any(&v194);
						if v196 {
							v200 = i4ce9294046907e96(cx, fp.wrapping_add(11776), v194[0], v194[1], a0, v30, a2, v191[0], v191[1], v27, v29, 0u64, 0u32);
							v203 = v200;
							break 'b57;
						} else {
							v203 = splat(v19 as u32);
							break 'b57;
						}
					}
					'b64: {
						v204 = bsl_r(v195, splat(0u32 as u32), v203);
						v205 = (fp as u64).wrapping_add(10496);
						v206 = (fp as u64).wrapping_add(14848);
						i7f14204c8602f79f(cx, fp.wrapping_add(11776), v3[0], v3[1], v204[0], v204[1], a4[0], a4[1], a5, a6, v205.wrapping_sub(v206));
						v209 = cne_r(v204, splat(0u32 as u32));
						v212 = and_r(v209, splat(if ((v128 != 4294967295u32)) { u32::MAX } else { 0 }));
						v213 = and_r(v3, v212);
						v214 = any(&v213);
						if v214 {
							v216 = add_r(splat(v128 as u32), v190);
							v217 = fla((fp as u64).wrapping_add(10496), 8);
							v218 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
							v220 = { let c0: R<2> = add_r(v216, v218); ib5be85581859deff(cx, fp.wrapping_add(11776), v213[0], v213[1], a0, v30, a2, v191[0], v191[1], v27, v29, a3, c0[0], c0[1]) };
							break 'b64;
						} else {
							break 'b64;
						}
					}
					v223 = fla((fp as u64).wrapping_add(10500), 8);
					v224 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
					v225 = add_r(v190, v224);
					v226 = any(&v3);
					if v226 {
						v228 = v189.wrapping_add(a5);
						if v226 {
							if ((v228 < v40)) {
								(v189, v190) = (v228, v225);
								continue 'l49;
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

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn ia5c343e72bbdea7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = ib888d2b624ca93e4(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `consolidate_digests_items_inner`, called.
pub(super) unsafe extern "C" fn ia5d48c2953723cec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i6f6012c039c58c8f(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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

/// `clif_f16_column`, called.
pub(super) unsafe extern "C" fn ia5e558a9d3066d08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v38: R<2>;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `house_header`'s chunk of every lane.
pub(super) unsafe fn ia6089f351830cf20(cx: Cx) {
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
	ia4e62c303319d666(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_encsum_items_n`, called.
pub(super) unsafe extern "C" fn ia628d1fc6df3de66(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i0cabbe0a0052c585(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v2[0], v2[1], v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(58880);
		i31c641512b205662(cx, fp.wrapping_add(32768), v2[0], v2[1], v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = v42.wrapping_mul(v40).wrapping_mul(6u32);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `wave_join_write_items_inner`, called.
pub(super) unsafe extern "C" fn ia63d070897e84161(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `phase_place`, called.
pub(super) unsafe extern "C" fn ia63fa2cc26c0b14d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v166: bool;
	let mut v199: u32;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: u32;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 2]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v72 = cne_r(v70, splat((0i64 as i32) as u32));
			v73 = bic_r(v3, v72);
			v74 = bsl_r(v73, splat(0u32 as u32), splat(1u32 as u32));
			v75 = (fp as u64).wrapping_add(11520);
			v76 = (fp as u64).wrapping_add(17408);
			i7f14204c8602f79f(cx, fp.wrapping_add(14336), v3[0], v3[1], v74[0], v74[1], a4[0], a4[1], a5, a6, v75.wrapping_sub(v76));
			v79 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
			v80 = v79;
			v81 = bic_r(v3, v80);
			v82 = bsl_r(v81, splat(0u32 as u32), splat(1u32 as u32));
			v83 = (fp as u64).wrapping_add(12032);
			i7f14204c8602f79f(cx, fp.wrapping_add(14336), v3[0], v3[1], v82[0], v82[1], a4[0], a4[1], a5, a6, v83.wrapping_sub(v76));
			v86 = and_r(v3, v72);
			v87 = any(&v86);
			if v87 {
				'b7: {
					v89 = fla((fp as u64).wrapping_add(11520), 8);
					v90 = ld_u32(((fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v91 = add_r(v46, v90);
					v92 = fla((fp as u64).wrapping_add(12032), 8);
					v93 = ld_u32(((fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v94 = add_r(v47, v93);
					v95 = lda_u64(a1, v86);
					v96 = lda_u64(a1, v86);
					v98 = lda_u32(add64(a1, splat64(16u64 as u64)), v86);
					v100 = lda_u32(add64(a1, splat64(20u64 as u64)), v86);
					v102 = lda_u32(add64(v96, splat64(16u64 as u64)), v86);
					v104 = cne_r(v102, splat(0u32 as u32));
					v105 = bic_r(v86, v104);
					v110 = lda_u32(add64(v95, cat_w(add_r(bsl_r(v105, v98, v100), v65), R([vdupq_n_u32(0); 2]))), v86);
					v111 = lda_u64(a1, v86);
					v113 = lda_u32(add64(a1, splat64(36u64 as u64)), v86);
					v114 = mul_r(splat(4u32 as u32), v91);
					sta_u32(add64(v111, cat_w(add_r(v113, v114), R([vdupq_n_u32(0); 2]))), v86, v110);
					v119 = lda_u64(a1, v86);
					v121 = lda_u32(add64(a1, splat64(40u64 as u64)), v86);
					v124 = add64(v119, cat_w(add_r(v121, v114), R([vdupq_n_u32(0); 2])));
					v125 = bic_r(v86, v80);
					sta_u32(v124, v86, bsl_r(v125, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v128 = lda_u64(a1, v86);
					v130 = lda_u32(add64(a1, splat64(48u64 as u64)), v86);
					sta_u32(add64(v128, cat_w(add_r(v130, v114), R([vdupq_n_u32(0); 2]))), v86, v94);
					v135 = and_r(v86, v80);
					v136 = add64(a0, splat64(184u64 as u64));
					v137 = lda_u64(v136, v135);
					v139 = lda_u32(add64(v137, splat64(12u64 as u64)), v135);
					v142 = and_r(v79, cne_r(v139, splat(0u32 as u32)));
					v143 = and_r(v86, v142);
					v144 = bic_r(v86, v142);
					v145 = any(&v143);
					if v145 {
						v156 = lda_u64(a1, v143);
						v158 = lda_u32(add64(a1, splat64(60u64 as u64)), v143);
						sta_u32(add64(v156, cat_w(add_r(v158, mul_r(splat(4u32 as u32), v94)), R([vdupq_n_u32(0); 2]))), v143, v110);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v166 = any(&v144);
				if v166 {
					v168 = and_r(v144, v80);
					v169 = any(&v168);
					if v169 {
						v172 = lda_u64(v136, v168);
						v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v168);
						(v177, v178) = (v168, 0u32);
						'l18: loop {
							v179 = any(&v177);
							if v179 {
								v182 = clt_r(splat(v178 as u32), v174);
								v183 = and_r(v177, v182);
								v184 = any(&v183);
								if v184 {
									v188 = lda_u64(add64(a2, splat64(336u64 as u64)), v183);
									v189 = lo::<2, 4>(v188);
									v190 = { let c0: R<2> = splat(v178 as u32); ia73e5f2a6c7021d7(cx, fp.wrapping_add(14336), v183[0], v183[1], a0[0], a0[1], a0[2], a0[3], v110[0], v110[1], c0[0], c0[1]) };
									v191 = add_r(v189, splat(40u32 as u32));
									v193 = idc420d2073e9f552(cx, fp.wrapping_add(16384), v183[0], v183[1], a2[0], a2[1], a2[2], a2[3], v191[0], v191[1], v94[0], v94[1], v178, v190[0], v190[1], v190[2], v190[3]);
									if v184 {
										v196 = v178.wrapping_add(1u32);
										(v177, v178) = (v183, v196);
										continue 'l18;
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
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v148 = fla((fp as u64).wrapping_add(11524), 8);
		v149 = ld_u32(((fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v150 = add_r(v46, v149);
		v151 = fla((fp as u64).wrapping_add(12036), 8);
		v152 = ld_u32(((fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v153 = add_r(v47, v152);
		v154 = any(&v3);
		if v154 {
			v199 = v45.wrapping_add(a5);
			if v154 {
				if ((v199 < 64u32)) {
					(v45, v46, v47) = (v199, v150, v153);
					continue 'l1;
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

/// `refs_header_items`'s chunk of every lane.
pub(super) unsafe fn ia664fb8553718b7e(cx: Cx) {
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
	i7c8b9607bd7875e2(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

