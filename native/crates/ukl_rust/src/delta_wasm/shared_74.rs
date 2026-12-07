//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief28a773bfc85848(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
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
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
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
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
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
								v134 = a2.wrapping_add(((v78.wrapping_mul(v47) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = (fp as u64).wrapping_add(28672);
								core::ptr::copy((v135 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v139 = (((v134 as u64)) as *const u64).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(35328), v108, v137, ((v139 as u32)));
								v143 = (((v141.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v144 = (v143 as u32);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v149);
						if v58 {
							v152 = v78.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v78 = v152;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief30b594d00a325c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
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
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46592), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			iafb74137ba2c8dac(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i6607c243d359cf84(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			ia5f6d3bbe92e429b(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			i272254d58c0a7941(cx, fp.wrapping_add(46592), v7, v130, v140, a30, a31, a27, v78);
			i4bcfeae6c331c615(cx, fp.wrapping_add(46592), v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `wv_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief6ba113f3a3661e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = ie1e0575341a8d21c(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i65ab734803e224c8(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i5cce62ecb4ea694f(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `wv_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iefd8998f8aacda70(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = i7eca5107deb94974(cx, fp.wrapping_add(2048), v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iefd9649b1efbedb3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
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
									v98 = i5d66f2ed37c960d5(cx, fp.wrapping_add(1536), v74, a0, v82, v85, v97);
									v99 = cne_r(v98, splat((0i64 as i32) as u32));
									v100 = v99;
									v101 = bic_r(v74, v100);
									v102 = any(&v101);
									if v102 {
										v109 = i6729923b1e4da6b4(cx, fp.wrapping_add(1536), v101, a0, v82, v85);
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
										v125 = i708319b07785cf7d(cx, fp.wrapping_add(1536), v118, a0, v122, v124, v82, v85);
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
											v204 = i0b2de4ef114f6caa(cx, fp.wrapping_add(1536), v194, v200, 0u32, v202, v203);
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
															v274 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(1536), v256, v272, v273);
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
													v297 = i5d66f2ed37c960d5(cx, fp.wrapping_add(1536), v287, a0, v222, v218, v296);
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
													v319 = i5d66f2ed37c960d5(cx, fp.wrapping_add(1536), v314, a0, v222, v218, v318);
													v320 = cne_r(v319, splat((0i64 as i32) as u32));
													v321 = v320;
													v322 = bic_r(v314, v321);
													v323 = any(&v322);
													if v323 {
														v326 = i6729923b1e4da6b4(cx, fp.wrapping_add(1536), v322, a0, v222, v218);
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
														v358 = i708319b07785cf7d(cx, fp.wrapping_add(1536), v345, a0, v355, v357, v222, v218);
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
									i88b1aaebe21affe7(cx, fp.wrapping_add(1536), v423, a0, v429);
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

/// `merge_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if003c9776be2486f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v97, v48, v101);
				i4af0c832c5fe290d(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if00f545094da7add(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = i982e8219f6a9b79f(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if0a4a9d0be7a03ae(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i4c0b9a7710f131ca(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if0b343f1123227c9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = ie7cc1f6abb289822(cx, fp.wrapping_add(0), v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if0d017837274056c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(27648), v8);
	v56 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27648), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27648), v8, v59);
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
				v106 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v106 != 0u64)) {
					v111 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v112 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v102, v53, v111);
					i254c1d8eaaf0ee22(cx, fp.wrapping_add(27648), v102, splat64(v112 as u64), add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v93)));
					return ;
				} else {
					if v103 {
						v118 = (fp as u64).wrapping_add(19968);
						i770b23ac1e0f162c(cx, fp.wrapping_add(27648), v102, v53, v70);
						v120 = (fp as u64).wrapping_add(43008);
						core::ptr::copy((v120 as u64) as *const u8, (v118 as u64) as *mut u8, 216);
						v123 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v124 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v102, v53, v123);
						v126 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v127 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v102, v53, v126);
						v129 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v130 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v102, v53, v129);
						ib76e1f29ecdc3f33(cx, fp.wrapping_add(27648), v102, splat64(v118 as u64), splat64(v124 as u64), v127, v130, v93);
						return ;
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

/// `wv_match_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if1cc4f5ee2b45c7e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v16 = if849c9e62872a191(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<2, 4>(v16);
		v19 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v37 = bsl_r(v28, v36, splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = add64(a1, splat64(8u64 as u64));
						v53 = lda_u64(v52, v48);
						v54 = add64(a1, splat64(40u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = ie1e0575341a8d21c(cx, fp.wrapping_add(4608), v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = i5cce62ecb4ea694f(cx, fp.wrapping_add(3584), v75, a1, v17, v63);
										(v62, v63, v64) = (v75, v79, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if1d702e24b59ca8f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v71: u32;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u32;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v152: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v153: R<2>;
	let mut v204: bool;
	let mut v170: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v206: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v253: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v42 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v6, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				i1a6d6c11aec563ac(cx, fp.wrapping_add(33792), v47, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v6, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v71 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), v69));
				v76 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v73), 1);
				v77 = add_r(v76, splat(20u32 as u32));
				v80 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v55, v77), 1);
				v82 = cne_r(v80, splat(0u32 as u32));
				v83 = and_r(v55, v82);
				v84 = any(&v83);
				if v84 {
					v89 = fla((fp as u64).wrapping_add(42240), 288);
					i708422408aae6328(cx, fp.wrapping_add(60928), v83, a0, a1, a4, a7, a8, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v91 = fla((fp as u64).wrapping_add(80384), 288);
					cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(80384), &v83, 288);
					v93 = fla((fp as u64).wrapping_add(51712), 288);
					cpyb((fp as u64).wrapping_add(51712), (fp as u64).wrapping_add(42240), &v83, 288);
					v95 = fla((fp as u64).wrapping_add(10240), 288);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(51712), &v83, 288);
					v97 = i9f9c012d7bc42891(cx, fp.wrapping_add(33792), v83, v95, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v98 = bsl_r(v83, v97, splat(v54 as u32));
					v99 = orr_r(v53, v83);
					(v102, v103) = (v99, v98);
					break 'b11;
				} else {
					(v102, v103) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v104 = bic_r(v55, v102);
			v105 = any(&v104);
			if v105 {
				'b16: {
					v107 = (((v61 as u64)) as *const u32).read_unaligned();
					v111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v107 as u32), a8), splat(1u32 as u32))));
					v114 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v104, v111), 1);
					v115 = fla((fp as u64).wrapping_add(19712), 184);
					v116 = fla((fp as u64).wrapping_add(25600), 184);
					ia5ee9aa413e89af1(cx, fp.wrapping_add(33792), v104, a0, a2, v114, a3, v39);
					v118 = fla((fp as u64).wrapping_add(52224), 184);
					cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(52224), &v104, 184);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(25600), &v104, 184);
					v124 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(0u32 as u32))));
					v127 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v104, v124), 1);
					v128 = v127;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v105 {
								'b30: {
									if ((a10 == 3u32)) {
										v187 = if849c9e62872a191(cx, fp.wrapping_add(33792), v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
										v188 = lo::<2, 4>(v187);
										v190 = lo::<2, 4>(shr64(v187, (32u64 as u32) % 64));
										v191 = i2001c300b1da97c3(cx, fp.wrapping_add(33792), v104, v115, v190, v188);
										(v200, v201, v202, v203) = (v104, v191, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v204 = any(&v200);
												if v204 {
													v209 = cne_r(v201, splat(4294967295u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														v214 = i8a3101877da5db9c(cx, fp.wrapping_add(33792), v210, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9, v201);
														v215 = v214;
														v216 = and_r(v210, v215);
														v217 = bsl_r(v216, splat(if true { u32::MAX } else { 0 }), v202);
														v218 = orr_r(v203, v216);
														v219 = bic_r(v210, v218);
														v220 = bic_r(v219, v102);
														v221 = any(&v220);
														if v221 {
															v224 = icb53e732bece0cf9(cx, fp.wrapping_add(33792), v220, v115, v190, v188, v201);
															(v200, v201, v202, v203) = (v220, v224, v217, v218);
															continue 'l29;
														} else {
															v206 = v217;
															break 'b42;
														}
													} else {
														v206 = v202;
														break 'b42;
													}
												} else {
													v206 = v202;
													break 'b42;
												}
											}
											if v105 {
												v227 = and_r(v206, splat(1));
												v228 = add_r(a9, splat(12u32 as u32));
												v231 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v228), 1);
												v237 = cne_r(v227, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v231.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v238 = bic_r(v104, v237);
												v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
												v198 = v239;
												break 'b30;
											} else {
												v198 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v193 = i697608b802ae0c3b(cx, fp.wrapping_add(33792), v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
										v194 = v193;
										v195 = bic_r(v104, v194);
										v196 = bsl_r(v195, splat(0u32 as u32), splat(1u32 as u32));
										v198 = v196;
										break 'b30;
									}
								}
								if v105 {
									'b52: {
										v242 = ceq_r(v198, splat(1u32 as u32));
										v245 = and_r(v242, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v246 = and_r(v104, v245);
										v247 = any(&v246);
										if v247 {
											i1a6d6c11aec563ac(cx, fp.wrapping_add(33792), v246, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v253 = bsl_r(v104, v198, v103);
									v87 = v253;
									break 'b10;
								} else {
									v87 = v103;
									break 'b10;
								}
							} else {
								v87 = v103;
								break 'b10;
							}
						}
					}
				}
				v132 = add_r(a9, splat(24u32 as u32));
				v135 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v104, v132), 1);
				v136 = if849c9e62872a191(cx, fp.wrapping_add(33792), v104, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9);
				v137 = lo::<2, 4>(v136);
				v139 = lo::<2, 4>(shr64(v136, (32u64 as u32) % 64));
				v140 = i2001c300b1da97c3(cx, fp.wrapping_add(33792), v104, v115, v139, v137);
				(v147, v148, v149) = (v104, v140, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v150 = any(&v147);
						if v150 {
							v156 = cne_r(v148, splat(4294967295u32 as u32));
							v157 = and_r(v147, v156);
							v158 = any(&v157);
							if v158 {
								'b39: {
									v161 = i8a3101877da5db9c(cx, fp.wrapping_add(33792), v157, splat64(a1 as u64), v115, v128, splat64(a7 as u64), a8, a9, v148);
									v162 = v161;
									v163 = and_r(v157, v162);
									v164 = any(&v163);
									if v164 {
										'b45: {
											if ((a11 != 0u64)) {
												ie709fa1d5c11dd10(cx, fp.wrapping_add(33792), v163, a7, a8, a11, add_r(a12, v149), splat((1i64 as i32) as u32), v135, v148);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v179 = bsl_r(v163, add_r(v149, splat(1u32 as u32)), v149);
										v170 = v179;
										break 'b39;
									} else {
										v170 = v149;
										break 'b39;
									}
								}
								v171 = bic_r(v157, v102);
								v172 = any(&v171);
								if v172 {
									v181 = icb53e732bece0cf9(cx, fp.wrapping_add(33792), v171, v115, v139, v137, v148);
									(v147, v148, v149) = (v171, v181, v170);
									continue 'l19;
								} else {
									v152 = v170;
									break 'b28;
								}
							} else {
								v152 = v149;
								break 'b28;
							}
						} else {
							v152 = v149;
							break 'b28;
						}
					}
					v153 = bsl_r(v104, v152, v103);
					v87 = v153;
					break 'b10;
				}
			} else {
				v87 = v103;
				break 'b10;
			}
		} else {
			v87 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v87;
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if1ec7d2038d1db45(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
		v19 = cne_r(v17, splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v20);
		if ((a2 == 0u32)) {
			v27 = 0u32;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v27 = 1u32;
				break 'b3;
			} else {
				v27 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return bsl_r(v21, splat(v27 as u32), splat(a2 as u32));
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if1fad67543563c1a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(232u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i8f2f867cd7411388(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = i4b63b49cd5c82199(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = i2ee3ba45ed1c74a1(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `sk_log2_q30`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if227f6bb9c360070(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<2, 4>(v10)), R([vdupq_n_u32(0); 2])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<2, 4>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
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
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if281cdf9ce1027e0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: i32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u32;
	'b5: {
		v2 = k;
		v10 = 0i32;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v20 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
			v21 = if85742168b6132ac(cx, fp.wrapping_add(2048), v2, v20, a3);
			v23 = ceq_r(v21, R([vdupq_n_u32(0); 2]));
			v24 = and_r(v2, v23);
			v25 = bic_r(v2, v24);
			v26 = any(&v25);
			if v26 {
				(v34, v35, v36, v37) = (v25, 0u32, splat(if true { u32::MAX } else { 0 }), v24);
				'l6: loop {
					'b11: {
						v38 = any(&v34);
						if v38 {
							v46 = clt_r(splat(v35 as u32), a1);
							v47 = and_r(v34, v46);
							v48 = any(&v47);
							if v48 {
								'b14: {
									v53 = add64(a0, splat64((((v35 as u64)).wrapping_mul(80u64)) as u64));
									v54 = fla((fp as u64).wrapping_add(2048), 80);
									cpy(at((fp as u64).wrapping_add(2048), iota(0), 80), l64(v53), &v47, 80);
									v56 = fla((fp as u64).wrapping_add(4608), 80);
									cpy(at((fp as u64).wrapping_add(4608), iota(0), 80), l64(v20), &v47, 80);
									v58 = fla((fp as u64).wrapping_add(2112), 80);
									v59 = cne_r(ld_u8(((fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
									v60 = v59;
									v61 = and_r(v47, v60);
									v62 = bic_r(v47, v60);
									v63 = any(&v61);
									if v63 {
										v66 = i48bedccc0641c023(cx, fp.wrapping_add(8192), v61, v54, v56, a3);
										v68 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v66.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
										v71 = v68;
										break 'b14;
									} else {
										v71 = splat(v10 as u32);
										break 'b14;
									}
								}
								'b17: {
									v72 = any(&v62);
									if v72 {
										v74 = i980a0f99cc74b431(cx, fp.wrapping_add(8192), v62, v54, a2, a3);
										v76 = bsl_r(v62, and_r(v74, splat(1)), v71);
										v79 = v76;
										break 'b17;
									} else {
										v79 = v71;
										break 'b17;
									}
								}
								v81 = cne_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v47, v81);
								v83 = bsl_r(v82, splat(if true { u32::MAX } else { 0 }), v36);
								v84 = orr_r(v37, v82);
								v85 = bic_r(v47, v84);
								v86 = any(&v85);
								if v86 {
									v88 = v35.wrapping_add(1u32);
									(v34, v35, v36, v37) = (v85, v88, v83, v84);
									continue 'l6;
								} else {
									(v40, v41) = (v84, v83);
									break 'b11;
								}
							} else {
								(v40, v41) = (v37, v36);
								break 'b11;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b11;
						}
					}
					v42 = bic_r(v25, v40);
					v43 = bsl_r(v42, splat(if false { u32::MAX } else { 0 }), v41);
					v30 = v43;
					break 'b5;
				}
			} else {
				v30 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i70b9c6cb885ae48f(cx, fp.wrapping_add(0), v2, v12, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if2a1a3445c03a19d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ic859f7234536d8fa(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if2e11a686f140565(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i6e20e4672312c072(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = ic704d57d1793fb00(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = ice07057a28c3e1de(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i5aebdf8c7c79025a(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if2f7b2cd81d404b5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = if4efe24dd03617c6(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if31496609229f88d(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i3b0a9e04dd0a747c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

