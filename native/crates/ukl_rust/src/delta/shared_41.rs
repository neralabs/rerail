//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_seal_inner`, called.
pub(super) unsafe extern "C" fn i81aa02ec9ae98662(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v8[0], v8[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v8[0], v8[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v8[0], v8[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = v79.wrapping_add(360u64);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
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
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = cne_r(v94, splat(0u32 as u32));
				v108 = and_r(v103, v107);
				v109 = orr_r(v102, v108);
				v110 = bic_r(v103, v109);
				v111 = any(&v110);
				if v111 {
					'b14: {
						v114 = (fp as u64).wrapping_add(19968);
						v115 = (fp as u64).wrapping_add(58880);
						i0cabbe0a0052c585(cx, fp.wrapping_add(38912), v110[0], v110[1], v53, v68, v71, false, v114.wrapping_sub(v115));
						v119 = (((v114.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v120 = v68.wrapping_add(4u64);
						v121 = (((v120 as u64)) as *const u32).read_unaligned();
						v122 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v110[0], v110[1], v53, v121);
						v123 = (fp as u64).wrapping_add(33792);
						v124 = (fp as u64).wrapping_add(41984);
						i155a4e818b410361(cx, fp.wrapping_add(38912), v110[0], v110[1], v122, v119, v123.wrapping_sub(v124));
						v128 = (((v123.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v129 = (((v120 as u64)) as *const u32).read_unaligned();
						v130 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v110[0], v110[1], v53, v129);
						v131 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v133 = (((v131 as u64)) as *const u64).read_unaligned();
						v135 = (((v133.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v135 != 0u32)))) {
							i4c1cb38bea537ef3(cx, fp.wrapping_add(38912), v110[0], v110[1], v114, v130);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						i04b268f53e8a00f2(cx, fp.wrapping_add(38912), v110[0], v110[1], v114, v123, v130, 0u64);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v145 = (((v131 as u64)) as *const u64).read_unaligned();
						v147 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v147 != 0u32)))) {
							v151 = v79.wrapping_add(372u64);
							v153 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v151 as u64)) as *mut u32).write_unaligned(((v153 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v159 = (((v131 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v161 != 0u32)) {
						v165 = (((v128.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v165)));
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
	}
}

/// `chains_count_items_inner`, called.
pub(super) unsafe extern "C" fn i81fcd9a2a824cc9b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i8de33ad058794304(cx, fp.wrapping_add(27136), v57[0], v57[1], v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i35af8be4738521ce(cx, fp.wrapping_add(28672), v108[0], v108[1], v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v57[0], v57[1], v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v57[0], v57[1]);
		return ;
	} else {
		return ;
	}
}

/// `merge_enc_items_n`, called.
pub(super) unsafe extern "C" fn i82379f17ce01b59e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v51: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(52736);
		i0cabbe0a0052c585(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v2[0], v2[1], v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v24);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v27);
		v29 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (fp as u64).wrapping_add(28928);
		v35 = (fp as u64).wrapping_add(46592);
		if2c714872097bb09(cx, fp.wrapping_add(32768), v2[0], v2[1], v28, v11, v33, v34.wrapping_sub(v35));
		v39 = (((v34.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = (((v34.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v43 = (((v29 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v51 = 0u32;
			break 'b3;
		} else {
			v49 = v41.wrapping_mul(v39);
			v51 = v49;
			break 'b3;
		}
	}
	return v51;
}

/// `consolidate_passes`'s chunk of every lane.
pub(super) unsafe fn i825464ca295b2cd5(cx: Cx) {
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
	i9650acf43cc84373(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `pcol_whole`, called.
pub(super) unsafe extern "C" fn i8271b9a2a754403f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i7780d2e64be53af2(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(8u64), a1[0], a1[1]);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i7780d2e64be53af2(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(72u64), a1[0], a1[1]);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `replace_rows_header_inner`, called.
pub(super) unsafe extern "C" fn i828804e47880b05b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u64;
	let mut v146: u32;
	let mut v129: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v152: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = (((v54.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v6[0], v6[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v6[0], v6[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v52) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v74.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v116 = v71.wrapping_add(8u64);
						v117 = (((v116 as u64)) as *const u32).read_unaligned();
						v118 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v106[0], v106[1], v54, v117);
						v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v121 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v106[0], v106[1], v54, v120);
						v123 = (((v74.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v126 = v121.wrapping_add(((((v123 as u32)) as u64)));
						if v107 {
							v146 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v146)) {
								v129 = 0u32;
								'l17: loop {
									v132 = (344u32.wrapping_add(4u32.wrapping_mul(v129)) as u64);
									v133 = v118.wrapping_add(v132);
									v135 = (((v126.wrapping_add(v132) as u64)) as *const u32).read_unaligned();
									(((v133 as u64)) as *mut u32).write_unaligned(v135);
									if v107 {
										v152 = v129.wrapping_add(1u32);
										if v107 {
											if ((v152 < v146)) {
												v129 = v152;
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v138 = (((v116 as u64)) as *const u32).read_unaligned();
					v139 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v106[0], v106[1], v54, v138);
					v140 = (((v116 as u64)) as *const u32).read_unaligned();
					v141 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v106[0], v106[1], v62, v140);
					v143 = (((v141.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v106[0], v106[1], v139, v143);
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

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i82b8e409309499bb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v28: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v28 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 368);
			v18 = (fp as u64).wrapping_add(19968);
			v19 = (fp as u64).wrapping_add(63488);
			i59f2bef32370ed7f(cx, fp.wrapping_add(32768), v0[0], v0[1], a0, v13, 0u32, a1, 1u32, a2, v18.wrapping_sub(v19));
			v22 = fla((fp as u64).wrapping_add(19968), 368);
			v23 = (l64(v22)[first(&v0) & 7] as u64);
			core::ptr::copy((v23 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v26 = ib2fa988c16469591(cx, fp.wrapping_add(32768), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3]);
			(v30, v31, v32) = (v0, v26, splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v30);
				if v33 {
					v36 = cne_r(v31, splat(4294967295u32 as u32));
					v37 = and_r(v30, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(2u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v37[0], v37[1], a0, c0[0], c0[1], v31[0], v31[1], c1[0], c1[1]) };
							v42 = eq64(v41, a3);
							v43 = v42;
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								v48 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(3u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(32768), v44[0], v44[1], a0, c0[0], c0[1], v31[0], v31[1], c1[0], c1[1]) };
								v50 = bsl_r(v44, eq64(v48, a4), v42);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v42;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = and_r(v37, v54);
						v57 = bsl_r(v55, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v59 = ib2fa988c16469591(cx, fp.wrapping_add(32768), v37[0], v37[1], v17[0], v17[1], v17[2], v17[3]);
							(v30, v31, v32) = (v37, v59, v57);
							continue 'l4;
						} else {
							v28 = v57;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `scan_gather`, called.
pub(super) unsafe extern "C" fn i82ce1e9af253c30d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64) -> u64 {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v105: u32;
	let mut v102: u32;
	let mut v113: u32;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v134: bool;
	let mut v137: bool;
	let mut v140: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ic267ca5807720d2b(cx, fp.wrapping_add(5120), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1, a2[0], a2[1], v40[0], v40[1]);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = v65;
					v67 = bic_r(v2, v66);
					v68 = bsl_r(v67, splat(0u32 as u32), splat(1u32 as u32));
					v69 = (fp as u64).wrapping_add(3584);
					v70 = (fp as u64).wrapping_add(8192);
					i7f14204c8602f79f(cx, fp.wrapping_add(5120), v2[0], v2[1], v68[0], v68[1], a6[0], a6[1], a7, a8, v69.wrapping_sub(v70));
					v73 = and_r(v2, v66);
					v74 = fla((fp as u64).wrapping_add(3584), 8);
					v75 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v79 = and_r(v65, clt_r(add_r(splat(v39 as u32), v75), splat(a7 as u32)));
					v80 = and_r(v2, v79);
					v81 = any(&v80);
					if v81 {
						v83 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v84 = add_r(splat(v39 as u32), v83);
						{ let i = words2(v84); stj_u32(v80, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v91 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v95 = and_r(v65, cge_r(add_r(splat(v39 as u32), v91), splat(a7 as u32)));
					v96 = bic_r(v2, v95);
					v98 = { let c0: R<2> = bsl_r(v96, splat(4294967295u32 as u32), v40); i1680ec648c3850be(cx, fp.wrapping_add(5120), v2[0], v2[1], c0[0], c0[1], a6[0], a6[1], a7, a8) };
					if ((v98 != 4294967295u32)) {
						v105 = v98;
						break 'b22;
					} else {
						v102 = v38.wrapping_add(a7);
						if ((v102 < v34)) {
							v105 = v102;
							break 'b22;
						} else {
							v105 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v105);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v113 = (((v26 as u64)) as *const u32).read_unaligned();
					v115 = fla((fp as u64).wrapping_add(3588), 8);
					v116 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v119 = clt_r(add_r(splat(v39 as u32), v116), splat(a7 as u32));
					v120 = and_r(v2, v119);
					v121 = bic_r(v2, v119);
					v122 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v124 = bsl_r(v121, splat(a7 as u32), add_r(splat(v39 as u32), v122));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words2(v124)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v130 = (((v26 as u64)) as *const u32).read_unaligned();
				v132 = any(&v2);
				if v132 {
					'b35: {
						v134 = (v130 < a7);
						if v134 {
							v137 = (v113 < v34);
							v140 = v137;
							break 'b35;
						} else {
							v140 = v134;
							break 'b35;
						}
					}
					if v140 {
						(v38, v39) = (v113, v130);
						continue 'l12;
					} else {
						(v46, v47) = (v113, v130);
						break 'b13;
					}
				} else {
					(v46, v47) = (v113, v130);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `consolidate_ranges_items_inner`, called.
pub(super) unsafe extern "C" fn i82df74d6864758b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = i161b00478b6e83ed(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `po_line`, called.
pub(super) unsafe extern "C" fn i82eec5f2e391b336(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3: u64, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u64;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v350: u64;
	let mut v131: R<4>;
	let mut v341: u64;
	let mut v133: R<4>;
	let mut v344: u64;
	let mut v135: R<4>;
	let mut v347: u64;
	let mut v137: R<4>;
	let mut v352: u64;
	let mut v139: R<4>;
	let mut v343: u64;
	let mut v141: R<4>;
	let mut v346: u64;
	let mut v143: R<4>;
	let mut v349: u64;
	let mut v145: R<4>;
	let mut v342: u64;
	let mut v147: R<4>;
	let mut v345: u64;
	let mut v149: R<4>;
	let mut v348: u64;
	let mut v151: R<4>;
	let mut v351: u64;
	let mut v163: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<2>;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v287: R<2>;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v290: bool;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v292: R<2>;
	let mut v208: u32;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v293: R<2>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v209: bool;
	let mut v329: u32;
	let mut v332: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v337: R<2>;
	let mut v238: R<4>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v32 = 0u32;
		v43 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(splat(v43 as u32), mul_r(splat(4u32 as u32), a5));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v45), 1);
		v50 = add_r(splat(336u32 as u32), mul_r(splat(4480u32 as u32), a5));
		v51 = add_r(v48, splat(16u32 as u32));
		v54 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v51), 1);
		v55 = add_r(v48, splat(20u32 as u32));
		v58 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v55), 1);
		v59 = add_r(v48, splat(36u32 as u32));
		v62 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v59), 1);
		v63 = add_r(v48, splat(40u32 as u32));
		v66 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v63), 1);
		v67 = add_r(v50, splat(416u32 as u32));
		v69 = add64(splat64(a2 as u64), cat_w(v67, R([vdupq_n_u32(0); 2])));
		v70 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v67), 1);
		{ let i = words2(v67); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v72 = ceq_r(v58, splat(0u32 as u32));
		v73 = v72;
		v74 = bic_r(v8, v73);
		v77 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v62)), splat(12u32 as u32));
		v80 = ldg_u32_o(base_on(&v74, 0u64.wrapping_add((a1 as u64))), ix_on(v74, v77), 1);
		v83 = orr_r(v72, cne_r(v80, splat(0u32 as u32)));
		v84 = and_r(v8, v83);
		v85 = any(&v84);
		if v85 {
			v87 = add_r(v50, splat(16u32 as u32));
			stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v87, 1, v84, splat(0u32 as u32));
			v93 = v84;
			break 'b3;
		} else {
			v93 = v25;
			break 'b3;
		}
	}
	v94 = bic_r(v8, v93);
	v95 = any(&v94);
	if v95 {
		'b8: {
			v97 = (l64(a0)[first(&v94) & 7] as u64);
			v99 = eq64(a0, splat64(v97 as u64));
			v100 = bic_r(v94, v99);
			v101 = any(&v100);
			if v101 {
				v104 = (fp as u64).wrapping_add(10240);
				v105 = (fp as u64).wrapping_add(31232);
				{ let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a3 as u64); let c2: R<4> = splat64(a2 as u64); if8edf8baab4e319c(cx, fp.wrapping_add(20480), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a5[0], a5[1], v48[0], v48[1], v104.wrapping_sub(v105)) };
				break 'b8;
			} else {
				v109 = (fp as u64).wrapping_add(10240);
				v110 = (fp as u64).wrapping_add(31232);
				i51bf7aae0efd0bc6(cx, fp.wrapping_add(20480), v94[0], v94[1], v97, a1, a3, a2, a5[0], a5[1], v48[0], v48[1], v109.wrapping_sub(v110));
				break 'b8;
			}
		}
		'b11: {
			v115 = ceq_r(v54, splat(4294967295u32 as u32));
			v116 = bic_r(v94, v115);
			v119 = bsl_w(v116, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v54, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v120 = add_r(v50, splat(420u32 as u32));
			v123 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v94, v120), 1);
			v124 = cat_w(v123, R([vdupq_n_u32(0); 2]));
			v126 = eq64(v124, splat64(0u64 as u64));
			v127 = and_r(v94, v126);
			v128 = bsl_w(v127, splat64(1u64 as u64), v124);
			v129 = fla((fp as u64).wrapping_add(14848), 4);
			v350 = (fp as u64).wrapping_add(14848);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v131 = fla((fp as u64).wrapping_add(15104), 4);
			v341 = (fp as u64).wrapping_add(15104);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v133 = fla((fp as u64).wrapping_add(15360), 4);
			v344 = (fp as u64).wrapping_add(15360);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v135 = fla((fp as u64).wrapping_add(15616), 4);
			v347 = (fp as u64).wrapping_add(15616);
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v137 = fla((fp as u64).wrapping_add(16128), 4);
			v352 = (fp as u64).wrapping_add(16128);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v139 = fla((fp as u64).wrapping_add(16384), 4);
			v343 = (fp as u64).wrapping_add(16384);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v141 = fla((fp as u64).wrapping_add(16640), 4);
			v346 = (fp as u64).wrapping_add(16640);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16640)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v143 = fla((fp as u64).wrapping_add(16896), 4);
			v349 = (fp as u64).wrapping_add(16896);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v145 = fla((fp as u64).wrapping_add(17152), 4);
			v342 = (fp as u64).wrapping_add(17152);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v147 = fla((fp as u64).wrapping_add(17408), 4);
			v345 = (fp as u64).wrapping_add(17408);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v149 = fla((fp as u64).wrapping_add(17664), 4);
			v348 = (fp as u64).wrapping_add(17664);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v151 = fla((fp as u64).wrapping_add(17920), 4);
			v351 = (fp as u64).wrapping_add(17920);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v94, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17920)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			if ((a6 != 0u64)) {
				ib01e1ede39becc71(cx, fp.wrapping_add(20480), v94[0], v94[1], a2, v50[0], v50[1], a6, a5[0], a5[1]);
				v163 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v157 = fla((fp as u64).wrapping_add(10240), 64);
					v158 = { let c0: R<2> = splat(0u32 as u32); let c1: R<4> = splat64(a2 as u64); icc118b2fcb86f662(cx, fp.wrapping_add(20480), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], v341, v342, c1[0], c1[1], c1[2], c1[3], false, v343) };
					v159 = v158;
					v160 = and_r(v94, v159);
					v161 = any(&v160);
					if v161 {
						v191 = { let c0: R<2> = splat(1u32 as u32); let c1: R<4> = splat64(a2 as u64); icc118b2fcb86f662(cx, fp.wrapping_add(20480), v160[0], v160[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], v344, v345, c1[0], c1[1], c1[2], c1[3], false, v346) };
						v192 = bsl_r(v160, v191, v158);
						v195 = v192;
						break 'b15;
					} else {
						v195 = v158;
						break 'b15;
					}
				}
				'b23: {
					v196 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
					v199 = orr_r(v196, ceq_r(v195, R([vdupq_n_u32(0); 2])));
					v200 = and_r(v94, v199);
					v201 = bic_r(v94, v199);
					v202 = any(&v200);
					if v202 {
						ide25f6e30bb81073(cx, fp.wrapping_add(20480), v200[0], v200[1], a2, v50[0], v50[1]);
						{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v200, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v208 = 3u32;
						break 'b23;
					} else {
						v208 = v32;
						break 'b23;
					}
				}
				v209 = any(&v201);
				if v209 {
					'b33: {
						v211 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v212 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v213 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v214 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v215 = clt_r(v211, v213);
						v216 = ceq_r(v211, v213);
						v220 = orr_r(v215, and_r(v216, lt64(v212, v214)));
						v221 = bic_r(v201, v220);
						v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
						v223 = and_r(v201, v220);
						v224 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v225 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v226 = bsl_w(v221, v225, v224);
						v227 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v228 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v229 = bsl_r(v221, v228, v227);
						v231 = bsl_r(v201, bsl_r(v221, splat(1u32 as u32), splat(2u32 as u32)), splat(v208 as u32));
						v232 = ceq_r(v70, splat(2u32 as u32));
						v233 = v232;
						v234 = bic_r(v201, v233);
						v235 = any(&v234);
						if v235 {
							v238 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v240 = { let c0: R<4> = shr64(v238, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(20480), v234[0], v234[1], c0[0], c0[1], c0[2], c0[3], v128[0], v128[1], v128[2], v128[3]) };
							v242 = bsl_r(v234, ge64(v240, splat64(250u64 as u64)), v232);
							v245 = v242;
							break 'b33;
						} else {
							v245 = v232;
							break 'b33;
						}
					}
					'b36: {
						v246 = v245;
						v247 = and_r(v201, v246);
						v248 = any(&v247);
						if v248 {
							v252 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)); let c2: R<4> = splat64(a2 as u64); i8e6889b3878a5dd4(cx, fp.wrapping_add(20480), v247[0], v247[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c2[0], c2[1], c2[2], c2[3]) };
							v253 = bsl_r(v247, v252, v245);
							v256 = v253;
							break 'b36;
						} else {
							v256 = v245;
							break 'b36;
						}
					}
					'b39: {
						v257 = v256;
						v258 = and_r(v201, v257);
						v259 = any(&v258);
						if v259 {
							v261 = { let c0: R<2> = splat(2u32 as u32); let c1: R<4> = splat64(a2 as u64); icc118b2fcb86f662(cx, fp.wrapping_add(20480), v258[0], v258[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], c0[0], c0[1], v347, v348, c1[0], c1[1], c1[2], c1[3], false, v349) };
							v262 = bsl_r(v258, v261, v256);
							v265 = v262;
							break 'b39;
						} else {
							v265 = v256;
							break 'b39;
						}
					}
					'b42: {
						v266 = v265;
						v267 = and_r(v201, v266);
						v268 = any(&v267);
						if v268 {
							v270 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v271 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v272 = clt_r(v270, v229);
							v273 = ceq_r(v270, v229);
							v277 = bsl_r(v267, orr_r(v272, and_r(v273, lt64(v271, v226))), v265);
							v280 = v277;
							break 'b42;
						} else {
							v280 = v265;
							break 'b42;
						}
					}
					v281 = v280;
					v282 = and_r(v201, v281);
					v283 = bsl_r(v282, splat(2u32 as u32), v222);
					v284 = bsl_r(v282, splat(5u32 as u32), v231);
					v285 = { let c0: R<4> = splat64(a2 as u64); icc118b2fcb86f662(cx, fp.wrapping_add(20480), v201[0], v201[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1], v157[2], v157[3], v119[0], v119[1], v119[2], v119[3], v283[0], v283[1], v350, v351, c0[0], c0[1], c0[2], c0[3], true, v352) };
					v163 = v284;
					break 'b11;
				} else {
					v163 = splat(v208 as u32);
					break 'b11;
				}
			}
		}
		v164 = add_r(v50, splat(0u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
		v167 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v94, shr64(v167, (16u64 as u32) % 64));
		v170 = add_r(v50, splat(8u32 as u32));
		v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
		v173 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v94, shr64(v173, (16u64 as u32) % 64));
		v176 = add_r(v50, splat(16u32 as u32));
		v178 = add64(splat64(a2 as u64), cat_w(v176, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v176); stj_u32(v94, v163, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v180 = add_r(v50, splat(20u32 as u32));
		v182 = add64(splat64(a2 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
		v183 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v180, 1, v94, v183);
		v185 = add_r(v48, splat(44u32 as u32));
		v187 = add64(splat64(a1 as u64), cat_w(v185, R([vdupq_n_u32(0); 2])));
		v188 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v185), 1);
		v189 = add_r(v48, splat(48u32 as u32));
		(v287, v288, v289) = (v94, 0u32, v189);
		'l14: loop {
			'b22: {
				v290 = any(&v287);
				if v290 {
					v306 = add_r(v48, splat(24u32 as u32));
					v309 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v287, v306), 1);
					v311 = clt_r(splat(v288 as u32), v309);
					v312 = and_r(v287, v311);
					v313 = any(&v312);
					if v313 {
						v316 = add_r(v289, splat(8u32 as u32));
						v319 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v312, v316), 1);
						v324 = bsl_r(v312, add_r(v289, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v319)))), v289);
						v325 = bic_r(v312, v93);
						v326 = any(&v325);
						if v326 {
							v329 = v288.wrapping_add(1u32);
							(v287, v288, v289) = (v325, v329, v324);
							continue 'l14;
						} else {
							v292 = v324;
							break 'b22;
						}
					} else {
						v292 = v289;
						break 'b22;
					}
				} else {
					v292 = v289;
					break 'b22;
				}
			}
			'b30: {
				v293 = add_r(v292, splat(12u32 as u32));
				v295 = add64(splat64(a1 as u64), cat_w(v293, R([vdupq_n_u32(0); 2])));
				v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
				v297 = and_r(v296, splat(16777216u32 as u32));
				v298 = add_r(v50, splat(24u32 as u32));
				v299 = add_r(v50, splat(1704u32 as u32));
				v300 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); i30ce68047e0c01cd(cx, fp.wrapping_add(20480), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v62[0], v62[1], v66[0], v66[1], v48[0], v48[1], c1[0], c1[1], c1[2], c1[3], v298[0], v298[1], v299[0], v299[1], true) };
				v302 = cne_r(v300, splat(0u32 as u32));
				v303 = and_r(v94, v302);
				v304 = any(&v303);
				if v304 {
					v332 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); i30ce68047e0c01cd(cx, fp.wrapping_add(20480), v303[0], v303[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], v62[0], v62[1], v66[0], v66[1], v48[0], v48[1], c1[0], c1[1], c1[2], c1[3], v298[0], v298[1], v299[0], v299[1], false) };
					{ let i = words2(v176); stj_u32(v303, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			{ let i = words2(v185); stj_u32(v94, v188, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v337 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v94, v293), 1);
			{ let i = words2(v293); stj_u32(v94, orr_r(v337, v297), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `house_hash_inner`, called.
pub(super) unsafe extern "C" fn i8313e4a785fc2a03(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v130: u32;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v236: u64;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v192: u32;
	let mut v195: u32;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: u32;
	let mut v205: R<2>;
	let mut v207: R<4>;
	let mut v209: u64;
	let mut v238: u64;
	let mut v211: R<2>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v228: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(40448);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23552), v7[0], v7[1], v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v7) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(23552), v7[0], v7[1], a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23552), v7[0], v7[1], v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v7, v114);
			v116 = bic_r(v7, v115);
			v117 = any(&v116);
			if v117 {
				'b12: {
					v119 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v66 as u64) as *const u8, (v119 as u64) as *mut u8, 176);
					v122 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v123 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v116[0], v116[1], v119, v122);
					v124 = (((v84 as u64)) as *const u64).read_unaligned();
					v126 = v123.wrapping_add(((v124 as u64)));
					v128 = (((v126.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v130 = (((v126.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v128 < v130)) {
						v136 = v128;
						break 'b12;
					} else {
						v136 = v130;
						break 'b12;
					}
				}
				v138 = cge_r(v107, splat(v136 as u32));
				v139 = and_r(v116, v138);
				v140 = orr_r(v115, v139);
				v141 = bic_r(v116, v140);
				v142 = any(&v141);
				if v142 {
					v144 = ie1691c7da75cbff1(cx, fp.wrapping_add(23552), v141[0], v141[1], v126, v107[0], v107[1], 0u32);
					v146 = { let c0: R<2> = (lo::<2, 4>(v144)); if29bf7ac1a461212(cx, fp.wrapping_add(23552), v141[0], v141[1], v66, c0[0], c0[1]) };
					v147 = ie1691c7da75cbff1(cx, fp.wrapping_add(23552), v141[0], v141[1], v126, v107[0], v107[1], 1u32);
					v148 = lo::<2, 4>(v147);
					v149 = ie1691c7da75cbff1(cx, fp.wrapping_add(23552), v141[0], v141[1], v126, v107[0], v107[1], 2u32);
					v150 = lo::<2, 4>(v149);
					v151 = fla((fp as u64).wrapping_add(20992), 4);
					v236 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v141, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v154 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v156 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v158 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v160 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v162 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v164 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v166 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v170 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(add_r(v150, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
					(v173, v174) = (v141, 0u32);
					'l15: loop {
						'b20: {
							v175 = any(&v173);
							if v175 {
								v182 = clt_r(splat(v174 as u32), v170);
								v183 = and_r(v173, v182);
								v184 = any(&v183);
								if v184 {
									i191c93b5edd037ae(cx, fp.wrapping_add(23552), v183[0], v183[1], v236, v146[0], v146[1], v146[2], v146[3], v148[0], v148[1], v150[0], v150[1], v174);
									v188 = bic_r(v183, v140);
									v189 = any(&v188);
									if v189 {
										v192 = v174.wrapping_add(1u32);
										(v173, v174) = (v188, v192);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v178 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v179 = ifb64803d849ff25c(cx, fp.wrapping_add(23552), v141[0], v141[1], v66, v178);
						if v142 {
							v195 = 0u32;
							'l25: loop {
								'b29: {
									if v142 {
										v200 = 0u32;
										'l28: loop {
											v202 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v107));
											v203 = 4u32.wrapping_mul(v195);
											v205 = add_r(add_r(v202, splat(v203 as u32)), splat(v200 as u32));
											v207 = add64(splat64(v179 as u64), cat_w(v205, R([vdupq_n_u32(0); 2])));
											v209 = ((v195 as u64)).wrapping_mul(4u64);
											v238 = v209.wrapping_shl(5u64 as u32);
											v211 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v238 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											v213 = 24u32.wrapping_sub(8u32.wrapping_mul(v200));
											{ let i = words2(v205); stj_u8(v141, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v211.0[r], vdupq_n_s32(-(((v213 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0xff)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v142 {
												v220 = v200.wrapping_add(1u32);
												if v142 {
													if ((v220 < 4u32)) {
														v200 = v220;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v142 {
									v228 = v195.wrapping_add(1u32);
									if v142 {
										if ((v228 < 8u32)) {
											v195 = v228;
											continue 'l25;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_count_items_inner`, called.
pub(super) unsafe extern "C" fn i8331e3bf4b51ebca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v7, v61);
	v63 = bic_r(v7, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i8de33ad058794304(cx, fp.wrapping_add(27136), v63[0], v63[1], v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v63, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v63, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v63, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v63, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								i0cabbe0a0052c585(cx, fp.wrapping_add(46592), v116[0], v116[1], v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v85);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v116[0], v116[1], v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(43776);
								v161 = (fp as u64).wrapping_add(49664);
								i155a4e818b410361(cx, fp.wrapping_add(46592), v116[0], v116[1], v158, v159, v160.wrapping_sub(v161));
								v165 = (((v160.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v166 = bsl_r(v116, splat(v165 as u32), v86);
								v167 = (((v156 as u64)) as *const u32).read_unaligned();
								v168 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v116[0], v116[1], v147, v167);
								v169 = v165;
								(v172, v173, v174) = (v169, v155, v166);
								break 'b25;
							} else {
								(v172, v173, v174) = (v45, v85, v86);
								break 'b25;
							}
						}
						v176 = (words2(bsl_r(v138, splat(0u32 as u32), splat(v172 as u32)))[first(&v63) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v63[0], v63[1], v93, v176);
						if v64 {
							v179 = v84.wrapping_add(1u32);
							if v64 {
								if ((v179 < v48)) {
									(v84, v85, v86) = (v179, v173, v174);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v63[0], v63[1]);
		return ;
	} else {
		return ;
	}
}

/// `rel_create`, called.
pub(super) unsafe extern "C" fn i8335c512ef4725f0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v38: R<2>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = ia93618731c43fd51(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words2(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = i127c16aae8aed8f2(cx, fp.wrapping_add(3584), v30[0], v30[1], a6);
			iea921a0402f1d59c(cx, fp.wrapping_add(3584), v30[0], v30[1], a0, v82[0], v82[1], v83[0], v83[1], a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			{ let c0: R<2> = add_r(v83, splat(a4.wrapping_mul(776u32) as u32)); iea921a0402f1d59c(cx, fp.wrapping_add(3584), v30[0], v30[1], a0, v89[0], v89[1], c0[0], c0[1], v86, 1u32, 6u32) };
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `rl_cell`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i833af477f5f8432c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	'b3: {
		v1 = k;
		v18 = ieedcf983b93db33c(cx, fp.wrapping_add(9216), v1[0], v1[1], a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = iffca1ac7ad1ed13a(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 32);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v30 = add64(v27, splat64(v29 as u64));
					v32 = iffca1ac7ad1ed13a(cx, fp.wrapping_add(9216), v1[0], v1[1], a0, a3, a4, 11u32.wrapping_add(v26));
					stj_u64(v1, v32, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v29 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
								continue 'l4;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 12);
				v44 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v42 as u32); iefcbfcac271983a2(cx, fp.wrapping_add(9216), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v27[0], v27[1], v27[2], v27[3], v43[0], v43[1], v43[2], v43[3]) };
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v60 = if29bf7ac1a461212(cx, fp.wrapping_add(9216), v48[0], v48[1], a0, v59[0], v59[1]);
					v61 = fla((fp as u64).wrapping_add(8196), 12);
					v62 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `wv_run_key`, called.
pub(super) unsafe extern "C" fn i834a3fc37a703dc3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v21: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: u32;
	v1 = k;
	v12 = add64(a0, splat64(176u64 as u64));
	v13 = lda_u64(v12, v1);
	v14 = ib40e2f0d08f5935b(cx, fp.wrapping_add(11264), v1[0], v1[1], v13[0], v13[1], v13[2], v13[3], a2[0], a2[1]);
	(v16, v17, v18) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v23 = lda_u64(v12, v16);
				v27 = lda_u32(add64(v23, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v16);
				v30 = and_r(clt_r(splat(v17 as u32), v27), v18);
				v31 = and_r(v16, v30);
				v32 = any(&v31);
				if v32 {
					'b9: {
						v38 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((v17 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
						v39 = and_r(v31, v38);
						v40 = any(&v39);
						if v40 {
							v43 = { let c0: R<2> = splat(v17 as u32); i6df3337434839141(cx, fp.wrapping_add(11264), v39[0], v39[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
							v48 = { let c0: R<2> = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v17))) as u32)); i71b4dd12c4e1c6f5(cx, fp.wrapping_add(11264), v39[0], v39[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
							v50 = bsl_r(v39, eq64(v43, v48), v18);
							v53 = v50;
							break 'b9;
						} else {
							v53 = v18;
							break 'b9;
						}
					}
					if v32 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18) = (v31, v55, v53);
						continue 'l1;
					} else {
						v21 = v53;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `wv_adder`, called.
pub(super) unsafe extern "C" fn i83641a2dfa69cfb5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = ibabb753c96cf243a(cx, fp.wrapping_add(2048), v37[0], v37[1], a0, a1[0], a1[1], v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ord_of`, called.
pub(super) unsafe extern "C" fn i8370bbd65e280493(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v106: u64;
	let mut v111: u32;
	let mut v114: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u64;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = ifb64803d849ff25c(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v23);
	v25 = (fp as u64).wrapping_add(6912);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	idf112c784c19d048(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v27, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v25 as u64) as *mut u8, 80);
	v33 = (fp as u64).wrapping_add(7008);
	v34 = (fp as u64).wrapping_add(6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(v35);
	v38 = 0u32;
	'l1: loop {
		'b4: {
			v39 = v25.wrapping_add(80u64);
			v42 = v39.wrapping_add((((v38 as u64)).wrapping_mul(4u64)));
			v43 = (((v34 as u64)) as *const u32).read_unaligned();
			if ((v38 < v43)) {
				v106 = (((v20 as u64)) as *const u64).read_unaligned();
				v111 = (((v106.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32);
				v114 = v111;
				break 'b4;
			} else {
				v114 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v42 as u64)) as *mut u32).write_unaligned(v114);
			v116 = any(&v2);
			if v116 {
				v118 = v38.wrapping_add(1u32);
				if v116 {
					if ((v118 < 4u32)) {
						v38 = v118;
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
		v46 = (fp as u64).wrapping_add(7016);
		v47 = (fp as u64).wrapping_add(6156);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		(((v46 as u64)) as *mut u32).write_unaligned(v48);
		v50 = (fp as u64).wrapping_add(7048);
		v51 = (((v47 as u64)) as *const u32).read_unaligned();
		v52 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v25 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
		v54 = (fp as u64).wrapping_add(19552);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v57 = i185331572a537aab(cx, fp.wrapping_add(23552), v2[0], v2[1], v24, v51, v55, v52.wrapping_add(80u64));
		(((v50 as u64)) as *mut u8).write_unaligned((((v57 != 4294967295u32)) as u8));
		v60 = (fp as u64).wrapping_add(7020);
		v61 = (fp as u64).wrapping_add(6960);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		v63 = (fp as u64).wrapping_add(6956);
		v64 = (((v63 as u64)) as *const u32).read_unaligned();
		(((v60 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v64));
		v67 = (fp as u64).wrapping_add(7024);
		v68 = (((v60 as u64)) as *const u32).read_unaligned();
		(((v67 as u64)) as *mut u32).write_unaligned(v68.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v73 = (fp as u64).wrapping_add(7028);
		v75 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v73 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v75 as u32))));
		v79 = (fp as u64).wrapping_add(7032);
		v80 = (((v73 as u64)) as *const u32).read_unaligned();
		(((v79 as u64)) as *mut u32).write_unaligned(v80.wrapping_add(32u32));
		v83 = (fp as u64).wrapping_add(7036);
		v84 = (((v79 as u64)) as *const u32).read_unaligned();
		v85 = (((v60 as u64)) as *const u32).read_unaligned();
		v87 = 4u32.wrapping_mul(v85).wrapping_add(7u32);
		(((v83 as u64)) as *mut u32).write_unaligned(v84.wrapping_add(((v87 & ((!7u32))))));
		v92 = (fp as u64).wrapping_add(7040);
		v93 = (((v83 as u64)) as *const u32).read_unaligned();
		v94 = (((v67 as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v93.wrapping_add(8u32.wrapping_mul(v94)));
		v98 = (fp as u64).wrapping_add(7044);
		v99 = (((v92 as u64)) as *const u32).read_unaligned();
		(((v98 as u64)) as *mut u32).write_unaligned(v99.wrapping_add(16u32));
		v102 = (fp as u64).wrapping_add(14336);
		v103 = a3.wrapping_add(v102);
		core::ptr::copy((v25 as u64) as *const u8, (v103 as u64) as *mut u8, 144);
		return ;
	}
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i83911d36cf63873e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v153: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v163: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v164: u64;
	let mut v143: u32;
	let mut v167: u64;
	let mut v174: u64;
	let mut v172: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v138 = (v137.count_ones() as u64);
				v140 = v90.wrapping_add(((v138 as u32)));
				v141 = any(&v5);
				if v141 {
					v143 = v89.wrapping_add(8u32);
					if v141 {
						if ((v143 < v81)) {
							(v89, v90) = (v143, v140);
							continue 'l15;
						} else {
							v94 = v140;
							break 'b16;
						}
					} else {
						v94 = v140;
						break 'b16;
					}
				} else {
					v94 = v140;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v153 = v106;
			break 'b22;
		} else {
			v153 = v42;
			break 'b22;
		}
	}
	'b28: {
		v154 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v153, 2u32);
		v156 = v83.wrapping_add(((v154 as u32)));
		v158 = v156.wrapping_add(v94.wrapping_mul(v103));
		if ((v158 < v42)) {
			v163 = v158;
			break 'b28;
		} else {
			v163 = v42;
			break 'b28;
		}
	}
	'b35: {
		v164 = ia8e0026196548ce1(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, v163, 8u32);
		if ((v103 >= 8u32)) {
			v167 = (!0u64);
			v174 = v167;
			break 'b35;
		} else {
			v172 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v174 = v172;
			break 'b35;
		}
	}
	return ((v164 & v174));
}

