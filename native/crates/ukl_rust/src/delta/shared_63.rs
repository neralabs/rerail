//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_seal_inner`, called.
pub(super) unsafe extern "C" fn ia6e4188a4cceb40f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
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
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(47104);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(30208), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i21caf6f2fed31640(cx, fp.wrapping_add(30208), v5[0], v5[1], a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i7ae4700ab417ae6a(cx, fp.wrapping_add(30208), v5[0], v5[1], v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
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
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(24576), 144);
				v104 = (fp as u64).wrapping_add(24576);
				v105 = (fp as u64).wrapping_add(44544);
				i740cbdde8501fa90(cx, fp.wrapping_add(30208), v100[0], v100[1], v50, v65, v68, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v111 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v113 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v114 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v100[0], v100[1], v50, v113);
				v115 = v114.wrapping_add(352u64);
				(((v115 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v111, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v100)] as u64));
				v119 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v100) as u64 * 144)) as *const u32).read_unaligned();
				ic6e866f819bab94b(cx, fp.wrapping_add(30208), v100[0], v100[1], v114, v119);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn ia6fe039ff9eeefd2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `change_rows_header_inner`, called.
pub(super) unsafe extern "C" fn ia709abcb4066fc42(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v6[0], v6[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v49) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v51, v114);
					v117 = (((v71.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v119 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v51, ((v117 as u32)));
					id2392b3d14e17849(cx, fp.wrapping_add(20480), v103[0], v103[1], v115, v119);
					v121 = (((v113 as u64)) as *const u32).read_unaligned();
					v122 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v103[0], v103[1], v51, v121);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v103[0], v103[1], v59, v123);
					v126 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v103[0], v103[1], v122, v126);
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

/// `consolidate_open_inner`, called.
pub(super) unsafe extern "C" fn ia71e2838567c2921(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v123: R<2>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v209: bool;
	let mut v206: u32;
	let mut v207: bool;
	let mut v212: R<4>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v231: R<4>;
	let mut v232: u64;
	let mut v233: u64;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(81920);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(65024), v7[0], v7[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v7) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(65024), v7[0], v7[1], a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(65024), v7[0], v7[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			'b16: {
				v126 = fla((fp as u64).wrapping_add(20992), 216);
				v127 = (fp as u64).wrapping_add(20992);
				v128 = (fp as u64).wrapping_add(84992);
				i767a4e028e321af8(cx, fp.wrapping_add(65024), v7[0], v7[1], v56, v71, v74, true, v127.wrapping_sub(v128));
				v132 = ld_u64(((fp as u64).wrapping_add(20992).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = v71.wrapping_add(4u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v7[0], v7[1], v56, v136);
				v138 = (fp as u64).wrapping_add(34816);
				v139 = (fp as u64).wrapping_add(68096);
				i7489e3539928ab5c(cx, fp.wrapping_add(65024), v7[0], v7[1], v137, v134[0], v134[1], v138.wrapping_sub(v139));
				v142 = (((v135 as u64)) as *const u32).read_unaligned();
				v143 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v7[0], v7[1], v56, v142);
				v144 = fla((fp as u64).wrapping_add(34816), 64);
				i0260676f41cf73d0(cx, fp.wrapping_add(65024), v7[0], v7[1], v144[0], v144[1], v144[2], v144[3], a30[0], a30[1], a31, a27);
				v146 = cne_r(a30, splat(0u32 as u32));
				v147 = v146;
				v148 = bic_r(v7, v147);
				v149 = any(&v148);
				if v149 {
					v151 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v148, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					v154 = (((fp as u64).wrapping_add(65024).wrapping_add(first(&v148) as u64 * 64)) as *const u64).read_unaligned();
					v156 = (((v154.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v158 = bsl_r(v148, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), v146);
					v161 = v158;
					break 'b16;
				} else {
					v161 = v146;
					break 'b16;
				}
			}
			v162 = v161;
			v163 = and_r(v7, v162);
			v164 = bic_r(v7, v163);
			v165 = any(&v164);
			if v165 {
				v168 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v169 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v164[0], v164[1], v56, v168);
				v171 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = v143.wrapping_add(432u64);
				v173 = (((fp as u64).wrapping_add(20992).wrapping_add(192u64).wrapping_add(first(&v164) as u64 * 216)) as *const u64).read_unaligned();
				v174 = ic4bf0f161e3fac98(cx, fp.wrapping_add(65024), v164[0], v164[1], v173, v169, v171, v172);
				if ((!v174)) {
					v178 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
					v180 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v164); if b != 0 { let a = l64(add64(v180, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v165 {
						'b25: {
							v186 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v187 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v164[0], v164[1], v56, v186);
							v188 = fla((fp as u64).wrapping_add(65024), 64);
							cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
							v190 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
							v192 = lda_u32_o(add64(v190, splat64(4u64 as u64)), v164);
							v193 = (fp as u64).wrapping_add(39168);
							v194 = (fp as u64).wrapping_add(78848);
							{ let c0: R<4> = splat64(v187 as u64); if90de104be2fec94(cx, fp.wrapping_add(65024), v164[0], v164[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v192[0], v192[1], v193.wrapping_sub(v194)) };
							v197 = fla((fp as u64).wrapping_add(39168), 104);
							i0c24e25ac15bf2dd(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v144[0], v144[1], v144[2], v144[3], v143, v197[0], v197[1], v197[2], v197[3], 3u32, v82);
							v199 = v82.wrapping_add(360u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = (v200 != 0u32);
							if v201 {
								v209 = v201;
								break 'b25;
							} else {
								v206 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v207 = (v206 != 0u32);
								v209 = v207;
								break 'b25;
							}
						}
						'b28: {
							if ((!v209)) {
								v212 = fla((fp as u64).wrapping_add(45824), 288);
								v213 = (fp as u64).wrapping_add(45824);
								v214 = (fp as u64).wrapping_add(90112);
								{ let c0: R<4> = splat64(v143 as u64); ib624155ff5af1793(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], c0[0], c0[1], c0[2], c0[3], v213.wrapping_sub(v214)) };
								i7e14d6cd7b2b0da4(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v143, v212[0], v212[1], v212[2], v212[3], v82);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v220 = (((v199 as u64)) as *const u32).read_unaligned();
							v221 = (v220 != 0u32);
							if v221 {
								v228 = v221;
								break 'b31;
							} else {
								v225 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								v228 = v226;
								break 'b31;
							}
						}
						if ((!v228)) {
							v231 = fla((fp as u64).wrapping_add(55040), 288);
							v232 = (fp as u64).wrapping_add(55040);
							v233 = (fp as u64).wrapping_add(90112);
							{ let c0: R<4> = splat64(v143 as u64); ib624155ff5af1793(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], c0[0], c0[1], c0[2], c0[3], v232.wrapping_sub(v233)) };
							i883e570ac673a2b8(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v143, v231[0], v231[1], v231[2], v231[3], v82);
							return ;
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

/// `probe_cmp`, called.
pub(super) unsafe extern "C" fn ia72aab436a72a8a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i95f13249315e9a4a(cx, fp.wrapping_add(4608), v17[0], v17[1], a1, a2[0], a2[1], ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i6362cfe443918932(cx, fp.wrapping_add(4608), v17[0], v17[1], a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `wn_empty_heap`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ia740fc9df220ccad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = (fp as u64).wrapping_add(1792);
			v19 = (fp as u64).wrapping_add(4096);
			i1f9accd32abaed9b(cx, fp.wrapping_add(3072), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], a4[0], a4[1], v18.wrapping_sub(v19));
			break 'b3;
		} else {
			v23 = (fp as u64).wrapping_add(1792);
			v24 = (fp as u64).wrapping_add(4096);
			i1d4dd2b07a4aefa1(cx, fp.wrapping_add(3072), v1[0], v1[1], v12, a3[0], a3[1], a4[0], a4[1], v23.wrapping_sub(v24));
			break 'b3;
		}
	}
	v28 = add_r(a3, splat(8u32 as u32));
	v29 = add64(a0, splat64(384u64 as u64));
	v30 = lda_u32(v29, v1);
	v36 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(8u32 as u32), v30)), splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v38, v39) = (v1, v36);
	'l4: loop {
		'b9: {
			v40 = any(&v38);
			if v40 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					v56 = fla((fp as u64).wrapping_add(1792), 8);
					v57 = ld_u32(((fp as u64).wrapping_add(1792)) as *const u8, iota(0), 8);
					v61 = lda_u64(add64(a0, cat_w(add_r(v57, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v52);
					v62 = { let c0: R<4> = splat64(a1 as u64); i2ee706f01d0ddb5a(cx, fp.wrapping_add(3072), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1], a5[0], a5[1], a6[0], a6[1], v61[0], v61[1], v61[2], v61[3]) };
					ia3178caa477eaa85(cx, fp.wrapping_add(3072), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], v62[0], v62[1]);
					v64 = i02113888598e4214(cx, fp.wrapping_add(3072), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], v56[0], v56[1], v56[2], v56[3], v39[0], v39[1]);
					v65 = bsl_r(v52, v64, v39);
					(v38, v39) = (v52, v65);
					continue 'l4;
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v42 = lda_u32(v29, v1);
		sta_u32_o(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(8u32 as u32), v42)), splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1, splat(0u32 as u32));
		return ;
	}
}

/// `packed_get`, called.
pub(super) unsafe extern "C" fn ia74a92fc528a6bef(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v16: i64;
	let mut v26: i64;
	let mut v18: u64;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: u32;
	let mut v28: i64;
	let mut v35: i64;
	let mut v36: u64;
	let mut v41: i64;
	let mut v46: u64;
	let mut v49: i64;
	'b3: {
		v4 = k;
		v11 = i905d42d9261e2d9f(cx, fp.wrapping_add(2560), v4[0], v4[1], a0, a2);
		v13 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 0u32)) {
			v16 = i8538458270ccecb4(cx, fp.wrapping_add(2560), v4[0], v4[1], v11, a1);
			v26 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = i905d42d9261e2d9f(cx, fp.wrapping_add(2560), v4[0], v4[1], a0, 0u32);
				v19 = i8538458270ccecb4(cx, fp.wrapping_add(2560), v4[0], v4[1], v18, a1);
				v21 = if19625d069180a4e(cx, fp.wrapping_add(2560), v4[0], v4[1], v11.wrapping_add(8u64), a1);
				v23 = (((v11.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v23 == 0u32)) {
					break 'b6;
				} else {
					if ((v23 >= 63u32)) {
						break 'b6;
					} else {
						v35 = if19625d069180a4e(cx, fp.wrapping_add(2560), v4[0], v4[1], v11.wrapping_add(72u64), a1);
						v36 = (v23 as u64);
						v41 = v35.wrapping_add(((v19 & ((1u64.wrapping_shl(v36 as u32).wrapping_sub(1u64) as i64)))));
						v46 = ((v21.wrapping_add(v19.wrapping_shr(((v23 as i64)) as u32)) as u64)).wrapping_shl(v36 as u32);
						v49 = (((v46 | ((v41 as u64)))) as i64);
						v26 = v49;
						break 'b3;
					}
				}
			}
			v28 = v21.wrapping_add(v19);
			v26 = v28;
			break 'b3;
		}
	}
	return v26;
}

/// `stats_of`, called.
pub(super) unsafe extern "C" fn ia7553da1ecb2efd1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v62: u32;
	let mut v72: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v77: bool;
	let mut v79: u32;
	let mut v58: u64;
	let mut v59: u64;
	v4 = k;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v23 = (fp as u64).wrapping_add(7168);
	v24 = v23.wrapping_add(40u64);
	v25 = (fp as u64).wrapping_add(16640);
	v26 = (fp as u64).wrapping_add(51712);
	i7bfe3ef8da0b9cd0(cx, fp.wrapping_add(34304), v4[0], v4[1], a0, a1, v25.wrapping_sub(v26));
	core::ptr::copy((v25 as u64) as *const u8, (v24 as u64) as *mut u8, 248);
	v31 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v23 as u64)) as *mut u32).write_unaligned(((v31 as u32)));
	v34 = (fp as u64).wrapping_add(7172);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v34 as u64)) as *mut u32).write_unaligned(((v36 as u32)));
	v39 = (fp as u64).wrapping_add(7176);
	v41 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v39 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
	v44 = (fp as u64).wrapping_add(7180);
	(((v44 as u64)) as *mut u32).write_unaligned(v22);
	v46 = (fp as u64).wrapping_add(7184);
	(((v46 as u64)) as *mut u32).write_unaligned(6u32);
	v48 = (fp as u64).wrapping_add(7188);
	(((v48 as u64)) as *mut u32).write_unaligned(2u32);
	v51 = 0u32;
	'l1: loop {
		'b4: {
			v52 = v23.wrapping_add(24u64);
			v54 = ((v51 as u64)).wrapping_mul(4u64);
			v55 = v52.wrapping_add(v54);
			if ((v51 == 0u32)) {
				v62 = i2f241aba377c076d(cx, fp.wrapping_add(34304), v4[0], v4[1], v24);
				v72 = v62;
				break 'b4;
			} else {
				v65 = (((v23.wrapping_add(v54) as u64)) as *const u32).read_unaligned();
				v70 = (((a1.wrapping_add(((v65.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v72 = v70;
				break 'b4;
			}
		}
		'b9: {
			(((v55 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v77 = any(&v4);
			if v77 {
				v79 = v51.wrapping_add(1u32);
				if v77 {
					if ((v79 < 3u32)) {
						v51 = v79;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v58 = (fp as u64).wrapping_add(25088);
		v59 = a2.wrapping_add(v58);
		core::ptr::copy((v23 as u64) as *const u8, (v59 as u64) as *mut u8, 288);
		return ;
	}
}

/// `sk_add`, called.
pub(super) unsafe extern "C" fn ia7629529c3a5e205(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v91: R<4>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v98: i64;
	let mut v100: u64;
	let mut v103: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: u64;
	let mut v117: u32;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v118: u64;
	let mut v127: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v222: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: i64;
	let mut v175: u32;
	let mut v227: u32;
	let mut v154: u64;
	let mut v155: i64;
	let mut v177: u64;
	let mut v178: u8;
	let mut v228: u64;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v159: i64;
	let mut v160: i64;
	let mut v187: u32;
	let mut v236: u32;
	let mut v246: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v165: u32;
	let mut v263: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v168: u64;
	let mut v169: u64;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v299: R<2>;
	let mut v286: u32;
	let mut v271: i64;
	let mut v302: bool;
	let mut v277: bool;
	let mut v280: i64;
	let mut v307: u32;
	let mut v309: u64;
	let mut v310: u8;
	let mut v319: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = ia0078430b1838a38(cx, fp.wrapping_add(4096), v11[0], v11[1], 0u64, 0u32, v37[0], v37[1], v37[2], v37[3]);
		v40 = lo::<2, 4>(shr64(v38, (56u64 as u32) % 64));
		v42 = orr_r(shl64(v38, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v44, v45, v46) = (v11, v42, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v47 = any(&v44);
				if v47 {
					v62 = eq64(and_r(v45, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v63 = and_r(v44, v62);
					v64 = any(&v63);
					if v64 {
						v68 = bsl_w(v63, shl64(v45, (1u64 as u32) % 64), v45);
						v70 = bsl_r(v63, add_r(v46, splat(1u32 as u32)), v46);
						(v44, v45, v46) = (v63, v68, v70);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v49 = add_r(v46, splat(1u32 as u32));
				v50 = a0.wrapping_add(80u64);
				v52 = add64(splat64(v50 as u64), cat_w(v40, R([vdupq_n_u32(0); 2])));
				v53 = ld_u8((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v11, v40), 1);
				v56 = cgt_r(v49, v53);
				v57 = and_r(v11, v56);
				v58 = any(&v57);
				if v58 {
					{ let i = words2(v40); stj_u8(v57, and_r(v49, splat(0xff)), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v77 = a0.wrapping_add(8u64);
				v78 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v78 == 3u64)) {
					v81 = a0.wrapping_add(51536u64);
					v82 = mul_r(v40, splat(32u32 as u32));
					v84 = clt_r(v49, splat(32u32 as u32));
					v85 = bic_r(v11, v84);
					v88 = sub_r(add_r(v82, bsl_r(v85, splat(32u32 as u32), v49)), splat(1u32 as u32));
					v91 = add64(splat64(v81 as u64), mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v92 = (a2 as u32);
					v93 = ld_u32((0u64.wrapping_add((v81 as u64))) as *const u8, ix_on(v11, v88), 4);
					{ let i = words2(v88); stj_u32(v11, add_r(v93, splat(v92 as u32)), |j| ((0u64.wrapping_add((v81 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v98 = (a2 as i64);
			i468f5dd7e5b0ab72(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, v38[0], v38[1], v38[2], v38[3], v98);
			v100 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v100.wrapping_add(a2));
			v103 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v103 == 2u64)) {
				v106 = i7f1246e62f0ff73a(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				v107 = v106;
				v108 = and_r(v11, v107);
				v109 = bic_r(v11, v108);
				v110 = any(&v109);
				if v110 {
					'b28: {
						if v110 {
							v117 = 0u32;
							'l27: loop {
								v118 = a0.wrapping_add(51536u64);
								(((v118.wrapping_add((((v117 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v110 {
									v127 = v117.wrapping_add(1u32);
									if v110 {
										if ((v127 < 8192u32)) {
											v117 = v127;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v110 {
							v146 = a0.wrapping_add(48u64);
							v147 = (((v146 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v147)) {
								v135 = 0u32;
								'l47: loop {
									'b62: {
										v136 = a0.wrapping_add(18768u64);
										v139 = v136.wrapping_add((((v135 as u64)).wrapping_mul(16u64)));
										v140 = v139.wrapping_add(0u64);
										v141 = (((v140 as u64)) as *const i64).read_unaligned();
										if ((v141 != (-1i64 as i64))) {
											v154 = v139.wrapping_add(8u64);
											v155 = (((v154 as u64)) as *const i64).read_unaligned();
											if ((v155 > (0i64 as i64))) {
												v159 = (((v140 as u64)) as *const i64).read_unaligned();
												v160 = (((v154 as u64)) as *const i64).read_unaligned();
												if6de7a2e82308373(cx, fp.wrapping_add(3072), v109[0], v109[1], a0, v159, ((v160 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v110 {
										v165 = v135.wrapping_add(1u32);
										if v110 {
											v168 = (v165 as u64);
											v169 = (((v146 as u64)) as *const u64).read_unaligned();
											if ((v168 < v169)) {
												v135 = v165;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						i570c02e3a35ada10(cx, fp.wrapping_add(3072), v109[0], v109[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
						if v110 {
							v175 = 0u32;
							'l55: loop {
								v177 = v50.wrapping_add(((v175 as u64)));
								v178 = i5f81e13174595c68(cx, fp.wrapping_add(4096), v109[0], v109[1], a0, v175);
								(((v177 as u64)) as *mut u8).write_unaligned(v178);
								if v110 {
									v187 = v175.wrapping_add(1u32);
									if v110 {
										if ((v187 < 256u32)) {
											v175 = v187;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					(((v77 as u64)) as *mut u64).write_unaligned(3u64);
					(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v112 = (((v77 as u64)) as *const u64).read_unaligned();
				if ((v112 == 1u64)) {
					v195 = ia7aad6eb78fe5256(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
					v196 = v195;
					v197 = and_r(v11, v196);
					v198 = bic_r(v11, v197);
					v199 = any(&v198);
					if v199 {
						'b37: {
							v204 = ge64s(a1, splat64((0i64 as i64) as u64));
							v206 = and_r(v204, lt64(v37, splat64(4294967296u64 as u64)));
							v207 = v206;
							v208 = and_r(v198, v207);
							v210 = (((base_on(&v208, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v213 = and_r(v206, splat(if ((v210 < 1024u64)) { u32::MAX } else { 0 }));
							v214 = and_r(v198, v213);
							v215 = bic_r(v198, v213);
							v216 = any(&v214);
							if v216 {
								i87aa60ef1b81029b(cx, fp.wrapping_add(3072), v214[0], v214[1], a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v222 = any(&v215);
							if v222 {
								if v222 {
									v227 = 0u32;
									'l57: loop {
										v228 = a0.wrapping_add(51536u64);
										(((v228.wrapping_add((((v227 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v222 {
											v236 = v227.wrapping_add(1u32);
											if v222 {
												if ((v236 < 8192u32)) {
													v227 = v236;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v199 {
								(v244, v245) = (v198, 0u32);
								'l67: loop {
									'b85: {
										v246 = a0.wrapping_add(2384u64);
										v250 = (((base_on(&v244, (v246.wrapping_add((((v245 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v251 = (v250 as u64);
										if ((v251 == 0u64)) {
											break 'b85;
										} else {
											v263 = any(&v244);
											if v263 {
												'b99: {
													v265 = and_r(v244, v213);
													v266 = bic_r(v244, v213);
													v267 = any(&v265);
													if v267 {
														v271 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														if8f66ef7334bead1(cx, fp.wrapping_add(3072), v265[0], v265[1], a0, v271.wrapping_add(((v245 as i64))), v251);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v277 = any(&v266);
												if v277 {
													v280 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													if6de7a2e82308373(cx, fp.wrapping_add(3072), v266[0], v266[1], a0, v280.wrapping_add(((v245 as i64))), v251);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v259 = bic_r(v244, v197);
									v260 = any(&v259);
									if v260 {
										v286 = v245.wrapping_add(1u32);
										if v260 {
											if ((v286 < 4096u32)) {
												(v244, v245) = (v259, v286);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v254 = bic_r(v198, v197);
						v255 = any(&v254);
						if v255 {
							'b96: {
								v294 = and_r(v254, v213);
								v295 = bic_r(v254, v213);
								v296 = any(&v294);
								if v296 {
									v299 = i7f1246e62f0ff73a(cx, fp.wrapping_add(3072), v294[0], v294[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v302 = any(&v295);
							if v302 {
								'b109: {
									i570c02e3a35ada10(cx, fp.wrapping_add(3072), v295[0], v295[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
									if v302 {
										v307 = 0u32;
										'l108: loop {
											v309 = v50.wrapping_add(((v307 as u64)));
											v310 = i5f81e13174595c68(cx, fp.wrapping_add(4096), v295[0], v295[1], a0, v307);
											(((v309 as u64)) as *mut u8).write_unaligned(v310);
											if v302 {
												v319 = v307.wrapping_add(1u32);
												if v302 {
													if ((v319 < 256u32)) {
														v307 = v319;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								(((v77 as u64)) as *mut u64).write_unaligned(3u64);
								(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v201 = (((v77 as u64)) as *const u64).read_unaligned();
					if ((v201 == 0u64)) {
						v327 = ic262f0d9a3e15a61(cx, fp.wrapping_add(3072), v11[0], v11[1], a0, a1[0], a1[1], a1[2], a1[3], v98);
						v329 = ceq_r(v327, R([vdupq_n_u32(0); 2]));
						v330 = and_r(v11, v329);
						v331 = any(&v330);
						if v331 {
							id83338d3b3cd2b41(cx, fp.wrapping_add(3072), v330[0], v330[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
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
	}
}

/// `rr_string`, called.
pub(super) unsafe extern "C" fn ia77f26c1ad121482(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v70: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b3: {
		v2 = k;
		v14 = fla((fp as u64).wrapping_add(1536), 24);
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			v21 = (fp as u64).wrapping_add(1536);
			v22 = (fp as u64).wrapping_add(5120);
			iff45a1e970af2db8(cx, fp.wrapping_add(3584), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v21.wrapping_sub(v22));
			break 'b3;
		} else {
			v26 = (fp as u64).wrapping_add(1536);
			v27 = (fp as u64).wrapping_add(5120);
			id24a98136a0a18c6(cx, fp.wrapping_add(3584), v2[0], v2[1], v15, a1[0], a1[1], v26.wrapping_sub(v27));
			break 'b3;
		}
	}
	'b6: {
		v32 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
		v34 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v36 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v37 = i2cf810f0bf2b27cc(cx, fp.wrapping_add(4608), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v39 = cne_r(and_r(v37, splat(65535u32 as u32)), splat(46u32 as u32));
		v41 = orr_r(v39, clt_r(v36, v34));
		v44 = orr_r(v41, clt_r(sub_r(v36, v34), splat(2u32 as u32)));
		v45 = v44;
		v46 = bic_r(v2, v45);
		v49 = lda_u8_o(add64(v32, cat_w(v34, R([vdupq_n_u32(0); 2]))), v46);
		v52 = orr_r(v44, cne_r(v49, splat((34i64 as i32) as u32)));
		v53 = v52;
		v54 = bic_r(v2, v53);
		v55 = sub_r(v36, splat(1u32 as u32));
		v58 = lda_u8_o(add64(v32, cat_w(v55, R([vdupq_n_u32(0); 2]))), v54);
		v62 = orr_r(v52, cne_r(v58, splat((34i64 as i32) as u32)));
		v63 = and_r(v2, v62);
		v64 = bic_r(v2, v63);
		v65 = any(&v64);
		if v65 {
			v67 = fla((fp as u64).wrapping_add(2304), 24);
			zrob((fp as u64).wrapping_add(2304), &v64, 24);
			stj_u64(v64, v32, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
			v70 = fla((fp as u64).wrapping_add(2312), 24);
			stj_u32(v64, add_r(v34, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
			v73 = fla((fp as u64).wrapping_add(2316), 24);
			stj_u32(v64, v55, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
			v75 = fla((fp as u64).wrapping_add(2320), 24);
			stj_u8(v64, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
			cpy(l64(a2), at((fp as u64).wrapping_add(2304), iota(0), 24), &v64, 24);
			v78 = i6a640e8ea5e4bbd8(cx, fp.wrapping_add(3584), v64[0], v64[1], v67[0], v67[1], v67[2], v67[3]);
			v79 = bsl_r(v64, v78, splat(if false { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b6;
		} else {
			v82 = splat(if false { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	return v82;
}

/// `order_fences`'s chunk of every lane.
pub(super) unsafe fn ia79a732f9cab79b1(cx: Cx) {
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
	i0103ecb6b812150e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `i128_sub`, called.
pub(super) unsafe extern "C" fn ia7a48700c45bec47(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v27: u64;
	'b3: {
		v0 = k;
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v14 = v8.wrapping_sub(v9);
		v15 = (v11 as u64);
		v17 = v15.wrapping_sub(((v13 as u64)));
		if ((v8 < v9)) {
			v22 = 1u32;
			break 'b3;
		} else {
			v22 = 0u32;
			break 'b3;
		}
	}
	v25 = (v17.wrapping_sub(((v22 as u64))) as i64);
	v26 = (fp as u64).wrapping_add(1536);
	v27 = a2.wrapping_add(v26);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v14);
	(((v27.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v25);
	return ;
}

/// `merge_sketch`'s chunk of every lane.
pub(super) unsafe fn ia7aa41d844eb275c(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i4f49dd84c4006bb9(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `sk_page_add`, called.
pub(super) unsafe extern "C" fn ia7aad6eb78fe5256(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v5: R<2>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: i64;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: u64;
	let mut v58: u64;
	let mut v63: u64;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<2>;
	'b3: {
		v5 = k;
		v16 = a0.wrapping_add(24u64);
		v17 = (((v16 as u64)) as *const i64).read_unaligned();
		v19 = lt64s(a1, splat64(v17 as u64));
		v20 = and_r(v5, v19);
		v21 = bic_r(v5, v20);
		v22 = any(&v21);
		if v22 {
			v24 = a1;
			v25 = (((v16 as u64)) as *const i64).read_unaligned();
			v27 = sub64(v24, splat64(((v25 as u64)) as u64));
			v29 = lt64(v27, splat64(4096u64 as u64));
			v30 = bic_r(v21, v29);
			v33 = bsl_r(v21, bsl_r(v30, splat(4294967295u32 as u32), (lo::<2, 4>(v27))), splat(4294967295u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v38 = ceq_r(v36, splat(4294967295u32 as u32));
		v39 = and_r(v5, v38);
		v40 = bic_r(v5, v39);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(2384u64);
				v46 = add64(splat64(v43 as u64), mul64(cat_w(v36, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v47 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v40, v36), 4);
				v48 = cat_w(v47, R([vdupq_n_u32(0); 2]));
				v50 = eq64(v48, splat64(0u64 as u64));
				v51 = and_r(v40, v50);
				v52 = any(&v51);
				if v52 {
					v57 = a0.wrapping_add(32u64);
					v58 = (((v57 as u64)) as *const u64).read_unaligned();
					(((v57 as u64)) as *mut u64).write_unaligned(v58.wrapping_add(1u64));
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v63 = a0.wrapping_add(40u64);
			v65 = mul64(mul64(splat64(2u64 as u64), v48), splat64(a2 as u64));
			v67 = add64(v65, splat64(a2.wrapping_mul(a2) as u64));
			v68 = (((v63 as u64)) as *const u64).read_unaligned();
			(((v63 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v68 as u64), v67))[last(&v40)] as u64));
			v71 = (a2 as u32);
			v72 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v40, v36), 4);
			{ let i = words2(v36); stj_u32(v40, add_r(v72, splat(v71 as u32)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v75 = bsl_r(v40, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v55 = v75;
			break 'b8;
		} else {
			v55 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v55;
}

/// `clif_tape_number`, called.
pub(super) unsafe extern "C" fn ia7d021deefbac6ba(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i8153962b46e8418c(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia3a354c36a58f412(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `rr_counted`, called.
pub(super) unsafe extern "C" fn ia7e29be29cf3d7b9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = iadc5f49ef82fe548(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1[0], a1[1]);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = iadc5f49ef82fe548(cx, fp.wrapping_add(2048), v12[0], v12[1], a0, a1[0], a1[1]);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn ia7f37795fbd0ca37(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v36[0], v36[1], a0, v37, v13, a2);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `clif_f17_end`, called.
pub(super) unsafe extern "C" fn ia81da459059f0adf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v30: u32;
	'b3: {
		v0 = k;
		v8 = i17325c1e72b3dfec(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a1, a2, a3);
		v12 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		v19 = i34f1a57bb1626b41(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1, a2, a3);
		if ((v19 < v18)) {
			v24 = v18;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	'b9: {
		v25 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v24 < v25)) {
			v30 = v24;
			break 'b9;
		} else {
			v30 = v25;
			break 'b9;
		}
	}
	return v30;
}

/// `po_arity`, called.
pub(super) unsafe extern "C" fn ia842917d7c941eb1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = clt_r(a2, splat(64u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = any(&v18);
		if v20 {
			v22 = v14.wrapping_add(1968u32);
			v23 = add_r(splat(v22 as u32), a2);
			v26 = ldg_u8_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v23), 1);
			v27 = v26;
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = bsl_r(v19, splat(255u32 as u32), v30);
		v33 = cne_r(v31, splat(255u32 as u32));
		v34 = and_r(v0, v33);
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = a1.wrapping_add(72u64);
			v39 = i8a99bc9135b3af1c(cx, fp.wrapping_add(12288), v35[0], v35[1], a0, a1, a2[0], a2[1]);
			v40 = i173e549ec72518a2(cx, fp.wrapping_add(12288), v35[0], v35[1], a0, v15, v38, v39[0], v39[1]);
			v41 = bsl_r(v35, v40, v31);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v31;
			break 'b6;
		}
	}
	return v44;
}

/// `ukl_ld_window`, called.
pub(super) unsafe extern "C" fn ia8b9202b32143c6c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			if ((a2 == 8u32)) {
				v26 = lda_u64_o(add64(a0, a1), v1);
				v22 = v26;
				break 'b5;
			} else {
				if ((a2 == 4u32)) {
					v32 = lda_u32_o(add64(a0, a1), v1);
					v33 = cat_w(v32, R([vdupq_n_u32(0); 2]));
					v22 = v33;
					break 'b5;
				} else {
					if ((a2 == 2u32)) {
						v39 = lda_u16_o(add64(a0, a1), v1);
						v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
						v22 = v40;
						break 'b5;
					} else {
						if ((a2 == 1u32)) {
							v46 = lda_u8_o(add64(a0, a1), v1);
							v47 = cat_w(v46, R([vdupq_n_u32(0); 2]));
							v22 = v47;
							break 'b5;
						} else {
							v50 = add64(a0, a1);
							v54 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
							v56 = sub64(v50, cat_w(v54, R([vdupq_n_u32(0); 2])));
							v57 = mul_r(v54, splat(8u32 as u32));
							v58 = lda_u64(v56, v1);
							v60 = shrv64(v58, and_r(lo::<2, 4>(cat_w(v57, R([vdupq_n_u32(0); 2]))), splat(63)));
							v61 = cne_r(v57, splat(0u32 as u32));
							v66 = and_r(v61, cgt_r(add_r(v57, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
							v67 = and_r(v1, v66);
							v68 = bic_r(v1, v66);
							v70 = lda_u64(add64(v56, splat64(8u64 as u64)), v67);
							v75 = bsl_w(v68, v60, orr_r(v60, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v57), R([vdupq_n_u32(0); 2]))), splat(63)))));
							v22 = v75;
							break 'b5;
						}
					}
				}
			}
		} else {
			v20 = ib168f9092264cb6a(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1], a1[2], a1[3], a2);
			v22 = v20;
			break 'b5;
		}
	}
	return v22;
}

/// `consolidate_stats_inner`, called.
pub(super) unsafe extern "C" fn ia8d52d27825631e3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v148: u64;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v119: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(72704);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(55808), v6[0], v6[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v6) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(55808), v6[0], v6[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(55808), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v50) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = (fp as u64).wrapping_add(20992);
			v124 = (fp as u64).wrapping_add(75776);
			i767a4e028e321af8(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v67, v70, true, v123.wrapping_sub(v124));
			v128 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v130);
			v132 = (fp as u64).wrapping_add(34816);
			v133 = (fp as u64).wrapping_add(58880);
			i7489e3539928ab5c(cx, fp.wrapping_add(55808), v6[0], v6[1], v131, v128[0], v128[1], v132.wrapping_sub(v133));
			v136 = (((v129 as u64)) as *const u32).read_unaligned();
			v137 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v136);
			v139 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v140 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v6[0], v6[1], v52, v139);
			v141 = fla((fp as u64).wrapping_add(34816), 64);
			v142 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v6, 64);
			v144 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v146 = lda_u32_o(add64(v144, splat64(4u64 as u64)), v6);
			v147 = (fp as u64).wrapping_add(39168);
			v148 = (fp as u64).wrapping_add(69632);
			{ let c0: R<4> = splat64(v140 as u64); if90de104be2fec94(cx, fp.wrapping_add(55808), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v122[0], v122[1], v122[2], v122[3], v146[0], v146[1], v147.wrapping_sub(v148)) };
			v151 = fla((fp as u64).wrapping_add(39168), 104);
			v152 = fla((fp as u64).wrapping_add(45824), 288);
			v153 = (fp as u64).wrapping_add(45824);
			v154 = (fp as u64).wrapping_add(80896);
			{ let c0: R<4> = splat64(v137 as u64); i40aec12d050855a5(cx, fp.wrapping_add(55808), v6[0], v6[1], v122[0], v122[1], v122[2], v122[3], c0[0], c0[1], c0[2], c0[3], v153.wrapping_sub(v154)) };
			{ let c0: R<4> = splat64(v137 as u64); if3d44810fd886e4c(cx, fp.wrapping_add(55808), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v151[0], v151[1], v151[2], v151[3], v152[0], v152[1], v152[2], v152[3], v79, a30[0], a30[1], a31, a28) };
			return ;
		}
	}
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn ia8e0026196548ce1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i040c67dcd782602c(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wn_probe`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ia90345de6df01d57(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v18: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v50: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v102: bool;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v137: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v104: R<2>;
	let mut v118: R<2>;
	let mut v123: R<4>;
	let mut v125: u64;
	let mut v145: u64;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v134: u32;
	'b3: {
		v0 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a3.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v18 = (a1 == 0u32);
		if v18 {
			v22 = 4u32;
			break 'b3;
		} else {
			v22 = 16u32;
			break 'b3;
		}
	}
	'b6: {
		v26 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v22) as u64)) as u64)), v0);
		v27 = sub_r(v26, splat(1u32 as u32));
		if v18 {
			v31 = 28u32;
			break 'b6;
		} else {
			v31 = 32u32;
			break 'b6;
		}
	}
	v35 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(v31) as u64)) as u64)), v0);
	v36 = add_r(splat(384u32 as u32), v35);
	v37 = ic6d9f7ab1c42575c(cx, fp.wrapping_add(4096), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1);
	v38 = ib3d639b0ebd9d6f7(cx, fp.wrapping_add(4096), v0[0], v0[1], a2[0], a2[1], a3, a4[0], a4[1]);
	v39 = and_r(v38, v27);
	(v41, v42, v43, v44, v45) = (v0, 0u32, v39, splat(v14 as u32), v6);
	'l7: loop {
		'b12: {
			v46 = any(&v41);
			if v46 {
				v54 = cle_r(splat(v42 as u32), v27);
				v55 = and_r(v41, v54);
				v56 = any(&v55);
				if v56 {
					'b17: {
						v60 = add_r(v36, mul_r(v43, v37));
						v63 = { let mut b = bits(&v55); let mut o = [0; 8]; if b != 0 { let a = l64(add64(a0, cat_w(v60, R([vdupq_n_u32(0); 2]))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v55, v65);
						v67 = bsl_r(v66, splat(4294967295u32 as u32), v44);
						v68 = orr_r(v45, v66);
						v69 = bic_r(v55, v68);
						v70 = any(&v69);
						if v70 {
							'b19: {
								v74 = ceq_r(v63, splat(1u32 as u32));
								v75 = and_r(v69, v74);
								v76 = any(&v75);
								if v76 {
									v88 = lda_u32(add64(a0, cat_w(add_r(v60, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
									v89 = ceq_r(v88, a2);
									(v99, v100, v101) = (v75, 0u32, v89);
									'l18: loop {
										'b26: {
											v102 = any(&v99);
											if v102 {
												v113 = and_r(clt_r(splat(v100 as u32), a4), v101);
												v114 = and_r(v99, v113);
												v115 = any(&v114);
												if v115 {
													v118 = add_r(v60, splat(8u32 as u32));
													v123 = lda_u64(add64(a0, cat_w(add_r(v118, splat(8u32.wrapping_mul(v100) as u32)), R([vdupq_n_u32(0); 2]))), v114);
													v125 = ((v100 as u64)).wrapping_mul(8u64);
													v145 = v125.wrapping_shl(5u64 as u32);
													v127 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64)).wrapping_add((v145 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v129 = bsl_r(v114, eq64(v123, v127), v101);
													v130 = bic_r(v114, v68);
													v131 = any(&v130);
													if v131 {
														v134 = v100.wrapping_add(1u32);
														(v99, v100, v101) = (v130, v134, v129);
														continue 'l18;
													} else {
														v104 = v129;
														break 'b26;
													}
												} else {
													v104 = v101;
													break 'b26;
												}
											} else {
												v104 = v101;
												break 'b26;
											}
										}
										v105 = bic_r(v75, v68);
										v106 = v104;
										v107 = and_r(v105, v106);
										v108 = bsl_r(v107, v60, v67);
										v109 = orr_r(v68, v107);
										(v92, v93) = (v109, v108);
										break 'b19;
									}
								} else {
									(v92, v93) = (v68, v67);
									break 'b19;
								}
							}
							v94 = bic_r(v69, v92);
							v97 = bsl_r(v94, and_r(add_r(v43, splat(1u32 as u32)), v27), v43);
							(v79, v80, v81) = (v92, v97, v93);
							break 'b17;
						} else {
							(v79, v80, v81) = (v68, v43, v67);
							break 'b17;
						}
					}
					v82 = bic_r(v55, v79);
					v83 = any(&v82);
					if v83 {
						v137 = v42.wrapping_add(1u32);
						(v41, v42, v43, v44, v45) = (v82, v137, v80, v81, v79);
						continue 'l7;
					} else {
						(v48, v49) = (v79, v81);
						break 'b12;
					}
				} else {
					(v48, v49) = (v45, v44);
					break 'b12;
				}
			} else {
				(v48, v49) = (v45, v44);
				break 'b12;
			}
		}
		v50 = bic_r(v0, v48);
		return bsl_r(v50, splat(4294967295u32 as u32), v49);
	}
}

/// `wn_needs`, called.
pub(super) unsafe extern "C" fn ia92659ebbbf6db1a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> bool {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v13: R<2>;
	let mut v21: R<2>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: bool;
	let mut v50: bool;
	let mut v106: R<4>;
	let mut v108: u32;
	let mut v111: bool;
	let mut v72: bool;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: bool;
	let mut v116: u32;
	let mut v113: u32;
	let mut v118: R<4>;
	let mut v120: u32;
	let mut v80: bool;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: bool;
	let mut v114: u32;
	let mut v135: u32;
	let mut v132: u32;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v86: bool;
	let mut v83: u32;
	let mut v133: u32;
	let mut v154: u32;
	let mut v91: u32;
	let mut v156: bool;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v92: bool;
	let mut v102: u32;
	'b5: {
		v13 = k;
		v21 = R([vdupq_n_u32(0); 2]);
		v30 = false;
		v32 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		if ((v32 != 0u64)) {
			'b6: {
				v36 = (((a0.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a0.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
				v39 = a0.wrapping_add(384u64);
				v40 = (((v39 as u64)) as *const u32).read_unaligned();
				v41 = (a1 > v40);
				if v41 {
					v61 = v41;
					break 'b6;
				} else {
					v54 = (((a0.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
					v56 = 2u32.wrapping_mul(v54.wrapping_add(a2));
					v58 = (((a0.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
					v59 = (v56 > v58);
					v61 = v59;
					break 'b6;
				}
			}
			'b14: {
				if v61 {
					v72 = v61;
					break 'b14;
				} else {
					v65 = (((a0.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
					v67 = 2u32.wrapping_mul(v65.wrapping_add(a3));
					v69 = (((a0.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
					v70 = (v67 > v69);
					v72 = v70;
					break 'b14;
				}
			}
			'b23: {
				if v72 {
					v80 = v72;
					break 'b23;
				} else {
					v75 = v36.wrapping_add(a4);
					v77 = (((a0.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v78 = (v75 > v77);
					v80 = v78;
					break 'b23;
				}
			}
			'b36: {
				if v80 {
					v86 = v80;
					break 'b36;
				} else {
					'b44: {
						v83 = v36.wrapping_sub(v38);
						if ((v38 > a4)) {
							v91 = v38;
							break 'b44;
						} else {
							v91 = a4;
							break 'b44;
						}
					}
					v92 = (v83 > v91);
					v86 = v92;
					break 'b36;
				}
			}
			if ((!v86)) {
				(v44, v45, v46, v47, v48, v49) = (v21, a1, 0u32, 0u32, 0u32, false);
				break 'b5;
			} else {
				v96 = (((a0.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
				v98 = (((a0.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
				v99 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((v99 > a1)) {
					v102 = (((v39 as u64)) as *const u32).read_unaligned();
					(v44, v45, v46, v47, v48, v49) = (v13, v102, v96, v98, v38, v30);
					break 'b5;
				} else {
					(v44, v45, v46, v47, v48, v49) = (v13, a1, v96, v98, v38, v30);
					break 'b5;
				}
			}
		} else {
			(v44, v45, v46, v47, v48, v49) = (v13, a1, 0u32, 0u32, 0u32, v30);
			break 'b5;
		}
	}
	'b13: {
		v50 = any(&v44);
		if v50 {
			'b17: {
				sta_u32(a5, v44, splat(v45 as u32));
				v106 = add64(a5, splat64(4u64 as u64));
				v108 = 4u32.wrapping_mul(v46.wrapping_add(a2));
				if v50 {
					if ((16u32 < v108)) {
						v113 = 16u32;
						'l20: loop {
							v114 = v113.wrapping_mul(2u32);
							if v50 {
								if ((v114 < v108)) {
									v113 = v114;
									continue 'l20;
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = 16u32;
						break 'b17;
					}
				} else {
					v116 = 16u32;
					break 'b17;
				}
			}
			'b28: {
				sta_u32(v106, v44, splat(v116 as u32));
				v118 = add64(a5, splat64(8u64 as u64));
				v120 = 4u32.wrapping_mul(v47.wrapping_add(a3));
				if v50 {
					if ((16u32 < v120)) {
						v132 = 16u32;
						'l33: loop {
							v133 = v132.wrapping_mul(2u32);
							if v50 {
								if ((v133 < v120)) {
									v132 = v133;
									continue 'l33;
								} else {
									v135 = v133;
									break 'b28;
								}
							} else {
								v135 = v133;
								break 'b28;
							}
						}
					} else {
						v135 = 16u32;
						break 'b28;
					}
				} else {
					v135 = 16u32;
					break 'b28;
				}
			}
			'b41: {
				sta_u32(v118, v44, splat(v135 as u32));
				v137 = add64(a5, splat64(12u64 as u64));
				v139 = 2u32.wrapping_mul(v48.wrapping_add(a4));
				if ((v139 > 1024u32)) {
					v154 = v139;
					break 'b41;
				} else {
					v154 = 1024u32;
					break 'b41;
				}
			}
			sta_u32(v137, v44, splat(v154 as u32));
			v156 = if any(&v44) { true } else { v49 };
			v111 = v156;
			break 'b13;
		} else {
			v111 = v49;
			break 'b13;
		}
	}
	return v111;
}

/// `enc_cost`, called.
pub(super) unsafe extern "C" fn ia93eaad00d007efa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: bool) -> u64 {
	let k = R([k_0, k_1]);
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

/// `ord_place`, called.
pub(super) unsafe extern "C" fn ia94ecfb50768f3c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u32, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v34: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v57: R<2>;
	let mut v62: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v10 = a4.wrapping_mul(16u32);
	v12 = mul_r(({ let w0 = words2(a5); let w1 = words2(splat(v10 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), splat(v10 as u32));
	v14 = mul_r(({ let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }), splat(a4 as u32));
	v16 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
	v21 = add_r(v12, sub_r(a5, v14));
	v24 = clt_r(sub_r(splat(a3 as u32), v12), splat(v10 as u32));
	v25 = bic_r(v0, v24);
	v27 = bsl_r(v25, add_r(v12, splat(v10 as u32)), splat(a3 as u32));
	(v29, v30, v31) = (v0, v12, v21);
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v37 = clt_r(v30, v27);
				v38 = and_r(v29, v37);
				v39 = any(&v38);
				if v39 {
					'b10: {
						v43 = ceq_r(v30, v14);
						v44 = and_r(v38, v43);
						v45 = bic_r(v38, v44);
						v46 = any(&v45);
						if v46 {
							v51 = clt_r(sub_r(v27, v30), splat(a4 as u32));
							v52 = bic_r(v45, v51);
							v54 = bsl_r(v52, add_r(v30, splat(a4 as u32)), v27);
							(v59, v60, v61) = (v45, v30, v54);
							'l9: loop {
								'b17: {
									v62 = any(&v59);
									if v62 {
										v69 = clt_r(v60, v61);
										v70 = and_r(v59, v69);
										v71 = any(&v70);
										if v71 {
											v76 = add_r(v60, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v61, v60).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v70, v78), 1);
											v82 = i4d0869c6a89aa1cf(cx, fp.wrapping_add(7680), v70[0], v70[1], a0[0], a0[1], a0[2], a0[3], v81[0], v81[1], v19[0], v19[1]);
											v83 = v82;
											v84 = and_r(v70, v83);
											v85 = bic_r(v70, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v60);
											v88 = bsl_r(v85, v76, v61);
											(v59, v60, v61) = (v70, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v66 = bsl_r(v45, add_r(v31, sub_r(v60, v30)), v31);
								v57 = v66;
								break 'b10;
							}
						} else {
							v57 = v31;
							break 'b10;
						}
					}
					if v39 {
						v91 = add_r(v30, splat(a4 as u32));
						(v29, v30, v31) = (v38, v91, v57);
						continue 'l1;
					} else {
						v34 = v57;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		return v34;
	}
}

/// `clif_tape_first_child`, called.
pub(super) unsafe extern "C" fn ia95017a6ebd50c41(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = if82f32fd013f5202(cx, fp.wrapping_add(1536), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = if60010f40c9a8cf6(cx, fp.wrapping_add(1536), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i21e7a9853a6c7fb3(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, v20, a3[0], a3[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_rhead`, called.
pub(super) unsafe extern "C" fn ia95489696ae03493(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v17 = (l64(a0)[first(&v0) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = add64(a0, splat64(184u64 as u64));
				v24 = lda_u64(v23, v0);
				v25 = mul_r(splat(8u32 as u32), a2);
				v31 = lda_u32_o(add64(v24, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(v23, v34);
					v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v34);
					(v50, v51) = (v34, v47);
					break 'b6;
				} else {
					(v50, v51) = (v6, splat(v13 as u32));
					break 'b6;
				}
			}
			v52 = bic_r(v0, v50);
			v53 = any(&v52);
			if v53 {
				'b11: {
					v55 = add64(a0, splat64(200u64 as u64));
					v56 = fla((fp as u64).wrapping_add(11264), 56);
					cpy(at((fp as u64).wrapping_add(11264), iota(0), 56), l64(v55), &v52, 56);
					v58 = fla((fp as u64).wrapping_add(11304), 56);
					v59 = ld_u32(((fp as u64).wrapping_add(11304)) as *const u8, iota(0), 56);
					v60 = cle_r(v59, splat(1u32 as u32));
					v61 = v60;
					v62 = bic_r(v52, v61);
					v63 = fla((fp as u64).wrapping_add(11308), 56);
					v64 = ld_u32(((fp as u64).wrapping_add(11308)) as *const u8, iota(0), 56);
					v68 = ceq_r(orr_r(v60, ceq_r(v64, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v69 = and_r(v52, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u64(v23, v69);
						v79 = lda_u32_o(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v25, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v69);
						v80 = bsl_r(v69, v79, v51);
						v81 = orr_r(v50, v69);
						(v84, v85) = (v81, v80);
						break 'b11;
					} else {
						(v84, v85) = (v50, v51);
						break 'b11;
					}
				}
				v86 = bic_r(v52, v84);
				v87 = any(&v86);
				if v87 {
					v89 = lda_u64(v23, v86);
					v90 = iffadb4cc09f911e9(cx, fp.wrapping_add(11264), v86[0], v86[1], v89[0], v89[1], v89[2], v89[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1]);
					v91 = bsl_r(v86, v90, v85);
					v39 = v91;
					break 'b5;
				} else {
					v39 = v85;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = i9eb6c95c85e1876d(cx, fp.wrapping_add(0), v0[0], v0[1], v17, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `src_cmp`, called.
pub(super) unsafe extern "C" fn ia98f92d3b7585dc7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v10: i32;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v27: R<2>;
	let mut v57: u32;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v10 = 0i32;
	v14 = add64(a0, splat64(184u64 as u64));
	v15 = lda_u64(v14, v1);
	v17 = lda_u32_o(add64(v15, splat64(0u64 as u64)), v1);
	(v19, v20, v21, v22) = (v1, 0u32, splat(v10 as u32), v6);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v36 = lda_u64(v14, v32);
					v40 = lda_u8(add64(v36, splat64(((48u32.wrapping_add(v20) as u64)) as u64)), v32);
					v41 = v40;
					v42 = i76d493d4ee7a643e(cx, fp.wrapping_add(9216), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1]);
					v43 = i76d493d4ee7a643e(cx, fp.wrapping_add(9216), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v41[0], v41[1]);
					v45 = ne64(v42, v43);
					v46 = and_r(v32, v45);
					v48 = lt64s(v42, v43);
					v49 = bic_r(v46, v48);
					v51 = bsl_r(v46, bsl_r(v49, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v21);
					v52 = orr_r(v22, v46);
					v53 = bic_r(v32, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v53, v57, v51, v52);
						continue 'l1;
					} else {
						(v25, v26) = (v52, v51);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `wv_srow`, called.
pub(super) unsafe extern "C" fn ia994caa6b7a34d60(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v22: i64;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v28: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: i64;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v96: R<4>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v22 = 0i64;
		v24 = and_r(a5, splat(255u32 as u32));
		v26 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v27 = a3.wrapping_add(324u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v28 as u32), a4), splat(0u32 as u32))));
		v35 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v3, v32), 1);
		v36 = ieeec6ce514dff585(cx, fp.wrapping_add(8704), v3[0], v3[1], a1, v35[0], v35[1], v24[0], v24[1]);
		v37 = add_r(v36, splat(4u32 as u32));
		v40 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v37), 1);
		v41 = i05ad92b8f2721b41(cx, fp.wrapping_add(8704), v3[0], v3[1], a2, v40[0], v40[1]);
		v42 = add_r(splat(4u32 as u32), v24);
		v43 = (((v27 as u64)) as *const u32).read_unaligned();
		v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v43 as u32), a4), v42)));
		v50 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v3, v47), 1);
		v51 = add_r(v36, splat(12u32 as u32));
		v54 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v51), 1);
		v56 = cne_r(and_r(v54, splat(536870912u32 as u32)), splat(0u32 as u32));
		v60 = and_r(v56, cne_r(and_r(v50, splat(1073741824u32 as u32)), splat(0u32 as u32)));
		v61 = and_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = add_r(v36, splat(8u32 as u32));
			v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v64), 1);
			v69 = ceq_r(v26, sub_r(v67, splat(1u32 as u32)));
			v72 = orr_r(v69, ceq_r(v50, splat(2147483647u32 as u32)));
			v73 = and_r(v61, v72);
			v74 = bic_r(v61, v73);
			v76 = bsl_r(v74, and_r(v50, splat(1073741823u32 as u32)), v50);
			(v79, v80, v81) = (v73, v76, (0i64 as i64));
			break 'b3;
		} else {
			(v79, v80, v81) = (v13, v50, v22);
			break 'b3;
		}
	}
	'b6: {
		v82 = bic_r(v3, v79);
		v83 = any(&v82);
		if v83 {
			v88 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(3u32 as u32))));
			v91 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v82, v88), 1);
			v92 = i9176daa2b2179cbc(cx, fp.wrapping_add(8704), v82[0], v82[1], a0, a2, v41[0], v41[1], v91[0], v91[1], v80[0], v80[1], v26[0], v26[1]);
			v93 = bsl_w(v82, v92, splat64(v81 as u64));
			v96 = v93;
			break 'b6;
		} else {
			v96 = splat64(v81 as u64);
			break 'b6;
		}
	}
	return v96;
}

/// `seq_b`, called.
pub(super) unsafe extern "C" fn ia9c04f011ec13de2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	v0 = k;
	v27 = ceq_r(a2, splat(0u32 as u32));
	v28 = bic_r(v0, v27);
	v29 = bsl_r(v28, splat(4u32 as u32), splat(3u32 as u32));
	v30 = lda_u64(a0, v0);
	v32 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v33 = add_r(v32, a1);
	v35 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v37 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v47 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v35, mul_r(add_r(mul_r(add_r(mul_r(v33, v37), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v48 = add_r(v47, a2);
	v50 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v52 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v54 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v58 = add_r(v50, mul_r(add_r(mul_r(v52, v54), splat(0u32 as u32)), splat(64u32 as u32)));
	v59 = fla((fp as u64).wrapping_add(5120), 32);
	v60 = add64(splat64(a3 as u64), v59);
	stj_u32(v0, v29, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

