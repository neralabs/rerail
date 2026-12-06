//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `cache_commit_commit`'s chunk of every lane.
pub(super) unsafe fn i918caefb1d720ed1(cx: Cx) {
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
	i79ec25132418161c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `consolidate_pscan`'s chunk of every lane.
pub(super) unsafe fn i91b96e035badc7dc(cx: Cx) {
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
	i826ab4a5e0a2a8c6(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `consolidate_digests_inner`, called.
pub(super) unsafe extern "C" fn i91bf31d50159b97a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v119: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(63488);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(46592), v6[0], v6[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v6) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(46592), v6[0], v6[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46592), v6[0], v6[1], v59);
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
			v124 = (fp as u64).wrapping_add(66560);
			i16f2f9b1bb968194(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v67, v70, true, v123.wrapping_sub(v124));
			v128 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v130);
			v132 = (fp as u64).wrapping_add(34816);
			v133 = (fp as u64).wrapping_add(49664);
			iee0448bf5190c878(cx, fp.wrapping_add(46592), v6[0], v6[1], v131, v128[0], v128[1], v132.wrapping_sub(v133));
			v136 = (((v129 as u64)) as *const u32).read_unaligned();
			v137 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v136);
			v139 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v140 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v6[0], v6[1], v52, v139);
			v141 = fla((fp as u64).wrapping_add(34816), 64);
			v142 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v144 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v146 = lda_u32_o(add64(v144, splat64(4u64 as u64)), v6);
			v147 = (fp as u64).wrapping_add(39168);
			v148 = (fp as u64).wrapping_add(72704);
			{ let c0: R<4> = splat64(v140 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(46592), v6[0], v6[1], c0[0], c0[1], c0[2], c0[3], v122[0], v122[1], v122[2], v122[3], v146[0], v146[1], v147.wrapping_sub(v148)) };
			v151 = fla((fp as u64).wrapping_add(39168), 104);
			i2d7ed4653dfbe39a(cx, fp.wrapping_add(46592), v6[0], v6[1], v122[0], v122[1], v122[2], v122[3], v141[0], v141[1], v141[2], v141[3], v151[0], v151[1], v151[2], v151[3], v79, a30[0], a30[1], a31, a28);
			return ;
		}
	}
}

/// `merge_pscan_items_inner`, called.
pub(super) unsafe extern "C" fn i91d53fcb442726b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = ic93acea80af8a7d4(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `rr_text`, called.
pub(super) unsafe extern "C" fn i9295e4efa6bc433f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v9: u64;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = i578d5d133e1d84eb(cx, fp.wrapping_add(2560), v1[0], v1[1], v13, v14, v15, a1[0], a1[1]);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i98dd62d9c1206b1e(cx, fp.wrapping_add(2560), v1[0], v1[1], v19, v14, v20, a1[0], a1[1]);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wv_writer`, called.
pub(super) unsafe extern "C" fn i929a0eb17fb9d7a5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v24: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	'b3: {
		v2 = k;
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v24 != 1610612737u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = ied76e7fcb0b59a9d(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, a3, a4, a5);
				v29 = (v28 != 4294967295u32);
				if v29 {
					v33 = (v28 != 4294967294u32);
					v36 = v33;
					break 'b6;
				} else {
					v36 = v29;
					break 'b6;
				}
			}
			'b9: {
				if v36 {
					v38 = (v28 != 4294967293u32);
					v41 = v38;
					break 'b9;
				} else {
					v41 = v36;
					break 'b9;
				}
			}
			'b12: {
				if v41 {
					v43 = (v28 != 4294967292u32);
					v46 = v43;
					break 'b12;
				} else {
					v46 = v41;
					break 'b12;
				}
			}
			if v46 {
				v31 = v28;
				break 'b3;
			} else {
				v31 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `ord_a0`, called.
pub(super) unsafe extern "C" fn i929e59b8a57ec5cd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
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
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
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

/// `ix_of`, called.
pub(super) unsafe extern "C" fn i92bbccf4e2a84c79(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	'b3: {
		v1 = k;
		v14 = fla((fp as u64).wrapping_add(7168), 480);
		v15 = fla((fp as u64).wrapping_add(22528), 216);
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			v22 = (fp as u64).wrapping_add(22528);
			v23 = (fp as u64).wrapping_add(68608);
			iddc1612ed35ae6de(cx, fp.wrapping_add(52736), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v22.wrapping_sub(v23));
			break 'b3;
		} else {
			v27 = (fp as u64).wrapping_add(22528);
			v28 = (fp as u64).wrapping_add(68608);
			ic38b3e773ca301a6(cx, fp.wrapping_add(52736), v1[0], v1[1], v16, v27.wrapping_sub(v28));
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v34 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v35 = lo::<2, 4>(v34);
		v36 = add64(v14, splat64(232u64 as u64));
		v37 = fla((fp as u64).wrapping_add(29440), 248);
		v38 = (l64(a1)[first(&v1) & 7] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v19, v41);
		v43 = any(&v42);
		if v43 {
			v45 = (fp as u64).wrapping_add(29440);
			v46 = (fp as u64).wrapping_add(70144);
			i7372d6e85a4bb8b9(cx, fp.wrapping_add(52736), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v45.wrapping_sub(v46));
			break 'b6;
		} else {
			v50 = (fp as u64).wrapping_add(29440);
			v51 = (fp as u64).wrapping_add(70144);
			ifcb6536fc77d264b(cx, fp.wrapping_add(52736), v1[0], v1[1], v16, v38, v50.wrapping_sub(v51));
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v56 = i4816197d30279b4d(cx, fp.wrapping_add(52736), v1[0], v1[1], v36[0], v36[1], v36[2], v36[3]);
	v60 = lda_u32_o(add64(a1, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v62, v63) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v64 = any(&v62);
			if v64 {
				v83 = clt_r(v63, v56);
				v84 = and_r(v62, v83);
				v85 = any(&v84);
				if v85 {
					v89 = bsl_r(v84, mul_r(v63, splat(2u32 as u32)), v63);
					(v62, v63) = (v84, v89);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v66 = fla((fp as u64).wrapping_add(37376), 480);
		v67 = add64(splat64(a2 as u64), v66);
		v68 = add64(v67, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v35, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v60, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v63, |j| (((fp as u64).wrapping_add(37376).wrapping_add((a2 as u64)).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `wv_given`, called.
pub(super) unsafe extern "C" fn i92ef82eaf6041069(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32_o(add64(v29, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
		v34 = id283bf94ed8b0df3(cx, fp.wrapping_add(11776), v4[0], v4[1], v27[0], v27[1], v27[2], v27[3], v33[0], v33[1]);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v37);
			v51 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v55 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(0u32 as u32))));
			v58 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v37, v55), 1);
			v60 = bsl_r(v37, cne_r(v58, v34), v35);
			v63 = v60;
			break 'b3;
		} else {
			v63 = v35;
			break 'b3;
		}
	}
	'b6: {
		v64 = v63;
		v65 = bic_r(v4, v64);
		v66 = any(&v65);
		if v66 {
			v68 = add64(a0, splat64(200u64 as u64));
			v69 = add64(a0, splat64(192u64 as u64));
			v70 = lda_u64(v69, v65);
			v71 = lda_u64(v69, v65);
			v73 = lda_u32_o(add64(v71, splat64(324u64 as u64)), v65);
			v80 = lda_u32_o(add64(v70, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v65);
			v81 = i97c9e6cd3fc88492(cx, fp.wrapping_add(11776), v65[0], v65[1], v68[0], v68[1], v68[2], v68[3], v80[0], v80[1]);
			v83 = bsl_r(v65, ceq_r(v81, R([vdupq_n_u32(0); 2])), v63);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v63;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v92 = lda_u64(v26, v89);
			v99 = lda_u32_o(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
			v100 = add64(a0, splat64(192u64 as u64));
			v101 = lda_u64(v100, v89);
			v102 = lda_u64(v100, v89);
			v104 = lda_u32_o(add64(v102, splat64(324u64 as u64)), v89);
			v111 = lda_u32_o(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a1), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
			v113 = ceq_r(v99, splat(4294967295u32 as u32));
			v114 = and_r(v89, v113);
			v115 = orr_r(v88, v114);
			v116 = bic_r(v89, v115);
			v117 = any(&v116);
			if v117 {
				(v124, v125, v126, v127) = (v116, 0u32, splat(if false { u32::MAX } else { 0 }), v115);
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v135 = lda_u64(v28, v124);
							v139 = lda_u32(add64(v135, cat_w(add_r(a3, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v124);
							v141 = clt_r(splat(v125 as u32), v139);
							v142 = and_r(v124, v141);
							v143 = any(&v142);
							if v143 {
								'b20: {
									v149 = add_r(a3, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v125))) as u32));
									v150 = lda_u64(v28, v142);
									v153 = lda_u32(add64(v150, cat_w(v149, R([vdupq_n_u32(0); 2]))), v142);
									v154 = ceq_r(v153, splat(3u32 as u32));
									v155 = v154;
									v156 = and_r(v142, v155);
									v157 = any(&v156);
									if v157 {
										v160 = lda_u64(v26, v156);
										v161 = { let c0: R<2> = splat(v125 as u32); id9a1881b14a04982(cx, fp.wrapping_add(11776), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v160[0], v160[1], v160[2], v160[3], v34[0], v34[1], v99[0], v99[1], v111[0], v111[1], c0[0], c0[1]) };
										v162 = lda_u64(v26, v156);
										v163 = lda_u64(v28, v156);
										v167 = lda_u32(add64(v163, cat_w(add_r(v149, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156);
										v170 = { let c0: R<2> = and_r(R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); id9a1881b14a04982(cx, fp.wrapping_add(11776), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v162[0], v162[1], v162[2], v162[3], v34[0], v34[1], v99[0], v99[1], v111[0], v111[1], c0[0], c0[1]) };
										v172 = bsl_r(v156, ne64(v161, v170), v154);
										v175 = v172;
										break 'b20;
									} else {
										v175 = v154;
										break 'b20;
									}
								}
								'b25: {
									v176 = v175;
									v177 = and_r(v142, v176);
									v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v126);
									v179 = orr_r(v127, v177);
									v180 = bic_r(v142, v179);
									v181 = any(&v180);
									if v181 {
										'b26: {
											v183 = ceq_r(v153, splat(4u32 as u32));
											v185 = orr_r(v183, ceq_r(v153, splat(5u32 as u32)));
											v186 = v185;
											v187 = and_r(v180, v186);
											v188 = any(&v187);
											if v188 {
												v196 = lda_u64(v26, v187);
												v197 = { let c0: R<2> = splat(v125 as u32); id9a1881b14a04982(cx, fp.wrapping_add(11776), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], v196[0], v196[1], v196[2], v196[3], v34[0], v34[1], v99[0], v99[1], v111[0], v111[1], c0[0], c0[1]) };
												v198 = lda_u64(v28, v187);
												v202 = lda_u32(add64(v198, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
												v203 = cat_w(v202, R([vdupq_n_u32(0); 2]));
												v207 = lda_u32(add64(v198, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
												v213 = bsl_r(v187, ne64(v197, orr_r(v203, shl64(cat_w(v207, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v185);
												v216 = v213;
												break 'b26;
											} else {
												v216 = v185;
												break 'b26;
											}
										}
										v217 = v216;
										v218 = and_r(v180, v217);
										v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v178);
										v220 = orr_r(v179, v218);
										(v191, v192) = (v220, v219);
										break 'b25;
									} else {
										(v191, v192) = (v179, v178);
										break 'b25;
									}
								}
								v193 = bic_r(v142, v191);
								v194 = any(&v193);
								if v194 {
									v222 = v125.wrapping_add(1u32);
									(v124, v125, v126, v127) = (v193, v222, v192, v191);
									continue 'l12;
								} else {
									(v130, v131) = (v191, v192);
									break 'b17;
								}
							} else {
								(v130, v131) = (v127, v126);
								break 'b17;
							}
						} else {
							(v130, v131) = (v127, v126);
							break 'b17;
						}
					}
					v132 = bic_r(v116, v130);
					v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v131);
					v120 = v133;
					break 'b11;
				}
			} else {
				v120 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v120 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v120;
}

/// `clif_bloom_mask`, called.
pub(super) unsafe extern "C" fn i9305318ad65b0a5d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<4>;
	let mut v30: R<4>;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v53: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = ic8942f42a3753fd5(cx, fp.wrapping_add(0), v4[0], v4[1], v11, a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `wave_filter_scan_inner`, called.
pub(super) unsafe extern "C" fn i933f870a99efe91c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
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
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v190: u32;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v201: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v186: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v212: u64;
	let mut v213: bool;
	let mut v222: u64;
	let mut v223: bool;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v258: u64;
	let mut v259: u32;
	let mut v266: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v284: u32;
	let mut v290: u64;
	let mut v295: R<2>;
	let mut v297: u32;
	let mut v303: u64;
	let mut v308: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v310: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v12[0], v12[1], v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v12) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v12[0], v12[1], a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v12[0], v12[1], v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v12, v110);
			v112 = bic_r(v12, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v137);
							if v141 {
								v147 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v148 = and_r(v137, v147);
								v149 = any(&v148);
								if v149 {
									'b24: {
										v153 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v160 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v163 = splat(if ((v160.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
										v164 = and_r(v148, v163);
										v165 = bic_r(v148, v164);
										v166 = bic_r(v165, v118);
										v167 = any(&v166);
										if v167 {
											v170 = icd8ea561c97f5fc5(cx, fp.wrapping_add(25088), v166[0], v166[1], v125, v128, v138, v134);
											if v170 {
												v180 = bsl_r(v166, add_r(v139, splat(((v160 & 268435455u32)) as u32)), v139);
												(v173, v174) = (v180, v140);
												break 'b24;
											} else {
												v184 = bsl_r(v166, add_r(v140, splat(((v160 & 268435455u32)) as u32)), v140);
												(v173, v174) = (v139, v184);
												break 'b24;
											}
										} else {
											(v173, v174) = (v139, v140);
											break 'b24;
										}
									}
									v175 = bic_r(v148, v118);
									v176 = any(&v175);
									if v176 {
										v186 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140) = (v175, v186, v173, v174);
										continue 'l12;
									} else {
										(v143, v144) = (v174, v173);
										break 'b17;
									}
								} else {
									(v143, v144) = (v140, v139);
									break 'b17;
								}
							} else {
								(v143, v144) = (v140, v139);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v190 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v190 != 0u32)) {
									v201 = 0u32;
									break 'b29;
								} else {
									v196 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v197 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v196);
									v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v201 = v199;
									break 'b29;
								}
							}
							v202 = v77.wrapping_add(28u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v203);
							v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v207 = 4u32.wrapping_mul(v133);
							v212 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v207 as u32), add_r(splat(v201 as u32), v143))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v213 = id7eb99bc5f9c8526(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 4u32, v212);
							if ((!v213)) {
								return ;
							} else {
								if v120 {
									v222 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v207 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v223 = id7eb99bc5f9c8526(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 7u32, v222);
									if ((!v223)) {
										return ;
									} else {
										if v120 {
											v230 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v231 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v230);
											id06a4bd889818a81(cx, fp.wrapping_add(25088), v119[0], v119[1], v125, v128, v231, v130, v134, 5u32);
											v234 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v235 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v234);
											v236 = (((v202 as u64)) as *const u32).read_unaligned();
											v237 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v236);
											v239 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v240 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v119[0], v119[1], v62, v239);
											(v243, v244, v245, v246) = (v119, 0u32, splat(v206 as u32), splat(v201 as u32));
											'l38: loop {
												'b43: {
													v247 = any(&v243);
													if v247 {
														v253 = splat(if ((v244 < v130)) { u32::MAX } else { 0 });
														v254 = and_r(v243, v253);
														v255 = any(&v254);
														if v255 {
															'b50: {
																v258 = v128.wrapping_add(324u64);
																v259 = (((v258 as u64)) as *const u32).read_unaligned();
																v266 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v259.wrapping_mul(v244).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v269 = splat(if ((v266.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
																v270 = and_r(v254, v269);
																v271 = bic_r(v254, v270);
																v272 = bic_r(v271, v118);
																v273 = any(&v272);
																if v273 {
																	v276 = icd8ea561c97f5fc5(cx, fp.wrapping_add(25088), v272[0], v272[1], v125, v128, v244, v134);
																	if v276 {
																		v284 = (((v258 as u64)) as *const u32).read_unaligned();
																		v290 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v284.wrapping_mul(v244).wrapping_add(3u32))) as u64)));
																		(((v290 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v245))[last(&v272)] as u32));
																		v295 = bsl_r(v272, add_r(v245, splat(((v266 & 268435455u32)) as u32)), v245);
																		(v279, v280) = (v295, v246);
																		break 'b50;
																	} else {
																		v297 = (((v258 as u64)) as *const u32).read_unaligned();
																		v303 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v297.wrapping_mul(v244).wrapping_add(3u32))) as u64)));
																		(((v303 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v246))[last(&v272)] as u32));
																		v308 = bsl_r(v272, add_r(v246, splat(((v266 & 268435455u32)) as u32)), v246);
																		(v279, v280) = (v245, v308);
																		break 'b50;
																	}
																} else {
																	(v279, v280) = (v245, v246);
																	break 'b50;
																}
															}
															v281 = bic_r(v254, v118);
															v282 = any(&v281);
															if v282 {
																v310 = v244.wrapping_add(1u32);
																(v243, v244, v245, v246) = (v281, v310, v279, v280);
																continue 'l38;
															} else {
																(v249, v250) = (v280, v279);
																break 'b43;
															}
														} else {
															(v249, v250) = (v246, v245);
															break 'b43;
														}
													} else {
														(v249, v250) = (v246, v245);
														break 'b43;
													}
												}
												if v120 {
													(((v235.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v249)[last(&v119)] as u32));
													(((v235.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v237.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v250)[last(&v119)] as u32));
													(((v237.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
							}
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
		}
	}
}

/// `po_bound`, called.
pub(super) unsafe extern "C" fn i936dda7a3833ad23(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: i64;
	let mut v31: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v43: bool;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v88: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v94: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v109: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v83: u32;
	let mut v120: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v132: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v159: u32;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u32;
	'b4: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
		v22 = cne_r(v20, splat(0u32 as u32));
		v23 = and_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add64(a1, splat64(24u64 as u64));
			v27 = lda_u64(v26, v23);
			v28 = add64(a1, splat64(32u64 as u64));
			v29 = lda_u64(v28, v23);
			v30 = ((-1i64 as i32) as i64);
			v31 = { let c0: R<4> = splat64(v30 as u64); let c1: R<4> = splat64(v30 as u64); ia37a8b0396d60ded(cx, fp.wrapping_add(11264), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], v27[0], v27[1], v27[2], v27[3], v29[0], v29[1], v29[2], v29[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3]) };
			(v39, v40, v41, v42) = (v23, 0u32, splat(if v17 { u32::MAX } else { 0 }), v11);
			'l3: loop {
				v43 = any(&v39);
				if v43 {
					v46 = clt_r(splat(v40 as u32), v31);
					v47 = and_r(v39, v46);
					v48 = any(&v47);
					if v48 {
						'b17: {
							v51 = lda_u64(v26, v47);
							v52 = lda_u64(v28, v47);
							v54 = { let c0: R<4> = splat64(v30 as u64); let c1: R<4> = splat64(v30 as u64); let c2: R<4> = splat64(((v40 as i64)) as u64); i3a241871d1f0bc7a(cx, fp.wrapping_add(11264), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
							v55 = cne_r(v54, splat(4294967295u32 as u32));
							v56 = v55;
							v57 = and_r(v47, v56);
							v58 = any(&v57);
							if v58 {
								v61 = lda_u64(v26, v57);
								v62 = cat_w(v54, R([vdupq_n_u32(0); 2]));
								v63 = fla((fp as u64).wrapping_add(10240), 8);
								v64 = i4c0b385e41f55e93(cx, fp.wrapping_add(11264), v57[0], v57[1], a0[0], a0[1], a0[2], a0[3], v61[0], v61[1], v61[2], v61[3], v62[0], v62[1], v62[2], v62[3], v63[0], v63[1], v63[2], v63[3]);
								v66 = bsl_r(v57, ceq_r(v64, splat(1u32 as u32)), v55);
								v69 = v66;
								break 'b17;
							} else {
								v69 = v55;
								break 'b17;
							}
						}
						v70 = v69;
						v71 = and_r(v47, v70);
						v72 = fla((fp as u64).wrapping_add(10240), 8);
						v73 = ld64n((fp as u64).wrapping_add(10240) as u64);
						v76 = and_r(v69, eq64(v73, a2));
						v77 = and_r(v47, v76);
						v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v41);
						v79 = orr_r(v42, v77);
						v80 = bic_r(v47, v79);
						v81 = any(&v80);
						if v81 {
							v83 = v40.wrapping_add(1u32);
							(v39, v40, v41, v42) = (v80, v83, v78, v79);
							continue 'l3;
						} else {
							(v34, v35) = (v79, v78);
							break 'b4;
						}
					} else {
						(v34, v35) = (v42, v41);
						break 'b4;
					}
				} else {
					(v34, v35) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v11, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v36 = bic_r(v4, v34);
		v37 = any(&v36);
		if v37 {
			(v90, v91, v92, v93) = (v36, 0u32, v34, v35);
			'l11: loop {
				'b20: {
					v94 = any(&v90);
					if v94 {
						v102 = lda_u32(add64(a1, splat64(52u64 as u64)), v90);
						v104 = clt_r(splat(v91 as u32), v102);
						v105 = and_r(v90, v104);
						v106 = any(&v105);
						if v106 {
							'b26: {
								v109 = (v91 as u64);
								v113 = eq64(and_r(shr64(a3, (v109 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v114 = and_r(v105, v113);
								v115 = bic_r(v105, v114);
								v116 = bic_r(v115, v92);
								v117 = any(&v116);
								if v117 {
									v120 = { let c0: R<2> = splat(v91 as u32); ibcb5fb4f478d7c97(cx, fp.wrapping_add(11264), v116[0], v116[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
									(v128, v129, v130, v131) = (v116, 0u32, v93, v92);
									'l25: loop {
										v132 = any(&v128);
										if v132 {
											v135 = clt_r(splat(v129 as u32), v120);
											v136 = and_r(v128, v135);
											v137 = any(&v136);
											if v137 {
												v140 = fla((fp as u64).wrapping_add(10240), 8);
												v141 = { let c0: R<2> = splat(v91 as u32); i7c4af4e21dc0a3a4(cx, fp.wrapping_add(11264), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v129, v140[0], v140[1], v140[2], v140[3]) };
												v142 = ceq_r(v141, splat(1u32 as u32));
												v143 = v142;
												v144 = and_r(v136, v143);
												v145 = ld64n((fp as u64).wrapping_add(10240) as u64);
												v148 = and_r(v142, eq64(v145, a2));
												v149 = and_r(v136, v148);
												v150 = bsl_r(v149, splat(if true { u32::MAX } else { 0 }), v130);
												v151 = orr_r(v131, v149);
												v152 = bic_r(v136, v151);
												v153 = any(&v152);
												if v153 {
													v156 = v129.wrapping_add(1u32);
													(v128, v129, v130, v131) = (v152, v156, v150, v151);
													continue 'l25;
												} else {
													(v123, v124) = (v151, v150);
													break 'b26;
												}
											} else {
												(v123, v124) = (v131, v130);
												break 'b26;
											}
										} else {
											(v123, v124) = (v131, v130);
											break 'b26;
										}
									}
								} else {
									(v123, v124) = (v92, v93);
									break 'b26;
								}
							}
							v125 = bic_r(v105, v123);
							v126 = any(&v125);
							if v126 {
								v159 = v91.wrapping_add(1u32);
								(v90, v91, v92, v93) = (v125, v159, v123, v124);
								continue 'l11;
							} else {
								(v96, v97) = (v123, v124);
								break 'b20;
							}
						} else {
							(v96, v97) = (v92, v93);
							break 'b20;
						}
					} else {
						(v96, v97) = (v92, v93);
						break 'b20;
					}
				}
				v98 = bic_r(v36, v96);
				v99 = bsl_r(v98, splat(if false { u32::MAX } else { 0 }), v97);
				v88 = v99;
				break 'b12;
			}
		} else {
			v88 = v35;
			break 'b12;
		}
	}
	return v88;
}

